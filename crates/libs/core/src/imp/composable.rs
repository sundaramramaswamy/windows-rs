use super::*;
use crate::{
    GUID, HRESULT, IInspectable, IInspectable_Vtbl, IUnknown, IUnknown_Vtbl, IUnknownImpl,
    Interface, OutRef, Ref, Result, RuntimeName,
    inspectable::{write_iids, write_runtime_name},
};
use core::ffi::c_void;
use core::marker::PhantomData;
use core::ptr::null_mut;

/// State held only by a composable base object.
#[doc(hidden)]
pub struct ComposableBase {
    outer: *mut c_void,
    class_name: &'static str,
}

// SAFETY: construction requires the outer to support all calls that can reach the base.
unsafe impl Send for ComposableBase {}
unsafe impl Sync for ComposableBase {}

/// The layout supplied by `#[implement(..., Composable = true)]`.
///
/// # Safety
///
/// `Self` must be a transparent wrapper over `ComCell<N, ComposableBase, Self::Impl>`.
/// Slot 0 is its default interface; slot `N - 1` is the non-delegating `IInspectable`.
/// `find_interface` must return only public slots with vtables matching their requested IIDs.
#[doc(hidden)]
pub unsafe trait ComposableImpl<const N: usize>: IUnknownImpl {
    fn find_interface(iid: &GUID) -> Option<usize>;
}

#[doc(hidden)]
pub struct ComposableObject<O, const N: usize>(PhantomData<O>);

impl<O: ComposableImpl<N>, const N: usize> ComposableObject<O, N> {
    fn cell(this: &O) -> &ComCell<N, ComposableBase, O::Impl> {
        unsafe { &*core::ptr::from_ref(this).cast() }
    }

    pub fn outer(this: &O) -> Option<&IInspectable> {
        unsafe { IInspectable::from_raw_borrowed(&Self::cell(this).base().outer) }
    }

    pub fn class_name(this: &O) -> &'static str {
        Self::cell(this).base().class_name
    }

    /// Allocates the base and returns its default interface. The inner owns the allocation; the
    /// public result owns a reference on the controlling outer (or the base if standalone).
    ///
    /// # Safety
    ///
    /// `make` must initialize the cell with the supplied state. If `outer` is non-null, it must
    /// retain the inner until teardown, allow `AddRef` during construction, and be valid for all
    /// calls that can reach the base. An inner can only obtain base interfaces while the caller
    /// also keeps the outer alive.
    pub unsafe fn create<C: Interface + RuntimeName>(
        outer: Ref<'_, IInspectable>,
        inner: OutRef<'_, IInspectable>,
        make: impl FnOnce(ComposableBase) -> O,
    ) -> Result<C> {
        const {
            assert!(N >= 2 && O::Identity::INSPECTABLE && C::INSPECTABLE);
            assert!(
                C::IID.to_u128() == O::Identity::IID.to_u128(),
                "the class must have the first implemented interface as its default interface"
            );
        }
        if inner.is_null() {
            return Err(E_POINTER.into());
        }

        let outer = outer.as_ref().map_or_else(null_mut, Interface::as_raw);
        let this = object_into_raw(make(ComposableBase {
            outer,
            class_name: C::NAME,
        }));
        unsafe {
            let this = this.as_ref();
            let cell = Self::cell(this);
            let inner_index = if outer.is_null() { 0 } else { N - 1 };
            inner.write(Some(IInspectable::from_raw(cell.interface(inner_index))))?;
            // Only AddRef is valid on the outer before the derived constructor finishes.
            Self::add_ref(this);
            Ok(C::from_raw(cell.interface(0)))
        }
    }

    /// # Safety
    ///
    /// `iid` must be null or readable and `result` must be null or writable.
    pub unsafe fn query(this: &O, iid: *const GUID, result: *mut *mut c_void) -> HRESULT {
        unsafe {
            if let Some(outer) = Self::outer(this) {
                outer.query(iid, result)
            } else {
                Self::query_local::<false>(this, iid, result)
            }
        }
    }

    unsafe fn query_local<const INNER: bool>(
        this: &O,
        iid: *const GUID,
        result: *mut *mut c_void,
    ) -> HRESULT {
        unsafe {
            if result.is_null() {
                return E_POINTER;
            }
            *result = null_mut();
            if iid.is_null() {
                return E_POINTER;
            }

            let cell = Self::cell(this);
            let iid = &*iid;
            if *iid == IUnknown::IID || *iid == IInspectable::IID {
                cell.count().add_ref();
                *result = cell.interface(if INNER { N - 1 } else { 0 });
            } else if let Some(index) = O::find_interface(iid) {
                // Find the implementation locally, but the interface we return delegates.
                Self::add_ref(this);
                *result = cell.interface(index);
            } else {
                return E_NOINTERFACE;
            }
            HRESULT(0)
        }
    }

    pub fn add_ref(this: &O) -> u32 {
        if let Some(outer) = Self::outer(this) {
            unsafe { (outer.vtable().base.AddRef)(outer.as_raw()) }
        } else {
            Self::cell(this).count().add_ref()
        }
    }

    /// # Safety
    ///
    /// `this` must be live and the caller must own a public reference to release.
    pub unsafe fn release(this: *mut O) -> u32 {
        unsafe {
            let outer = Self::cell(&*this).base().outer;
            if let Some(outer) = IInspectable::from_raw_borrowed(&outer) {
                // The outer may destroy this base during Release.
                return (outer.vtable().base.Release)(outer.as_raw());
            }
            Self::release_local(this)
        }
    }

    unsafe fn release_local(this: *mut O) -> u32 {
        let remaining = unsafe { Self::cell(&*this).count().release() };
        if remaining == 0 {
            _ = unsafe { object_from_raw(this) };
        }
        remaining
    }

    pub const INNER_VTABLE: IInspectable_Vtbl = Self::inner_vtable();

    const fn inner_vtable() -> IInspectable_Vtbl {
        unsafe fn owner<O, const N: usize>(this: *mut c_void) -> *mut O {
            unsafe { this.cast::<*mut c_void>().sub(N - 1).cast() }
        }
        unsafe extern "system" fn query<O: ComposableImpl<N>, const N: usize>(
            this: *mut c_void,
            iid: *const GUID,
            result: *mut *mut c_void,
        ) -> HRESULT {
            unsafe { ComposableObject::query_local::<true>(&*owner::<O, N>(this), iid, result) }
        }
        unsafe extern "system" fn add_ref<O: ComposableImpl<N>, const N: usize>(
            this: *mut c_void,
        ) -> u32 {
            unsafe {
                ComposableObject::cell(&*owner::<O, N>(this))
                    .count()
                    .add_ref()
            }
        }
        unsafe extern "system" fn release<O: ComposableImpl<N>, const N: usize>(
            this: *mut c_void,
        ) -> u32 {
            unsafe { ComposableObject::release_local(owner::<O, N>(this)) }
        }
        unsafe extern "system" fn get_iids<O: IUnknownImpl>(
            _: *mut c_void,
            count: *mut u32,
            values: *mut *mut GUID,
        ) -> HRESULT {
            unsafe { write_iids(O::COMPOSABLE_IIDS, count, values) }
        }
        unsafe extern "system" fn class_name<O: ComposableImpl<N>, const N: usize>(
            this: *mut c_void,
            value: *mut *mut c_void,
        ) -> HRESULT {
            unsafe {
                write_runtime_name(ComposableObject::class_name(&*owner::<O, N>(this)), value)
            }
        }
        unsafe extern "system" fn trust_level<O: ComposableImpl<N>, const N: usize>(
            this: *mut c_void,
            value: *mut i32,
        ) -> HRESULT {
            unsafe { (*owner::<O, N>(this)).GetTrustLevel(value) }
        }
        IInspectable_Vtbl {
            base: IUnknown_Vtbl {
                QueryInterface: query::<O, N>,
                AddRef: add_ref::<O, N>,
                Release: release::<O, N>,
            },
            GetIids: get_iids::<O>,
            GetRuntimeClassName: class_name::<O, N>,
            GetTrustLevel: trust_level::<O, N>,
        }
    }
}
