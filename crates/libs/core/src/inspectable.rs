use super::*;
use core::ffi::c_void;
use core::ptr::null_mut;

/// The base interface for WinRT classes, interfaces, and boxed values.
///
/// See [IInspectable](https://learn.microsoft.com/windows/win32/api/inspectable/).
#[repr(transparent)]
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct IInspectable(pub IUnknown);

interface_hierarchy!(IInspectable, IUnknown);

impl IInspectable {
    /// Returns the canonical type name for the underlying object.
    pub fn GetRuntimeClassName(&self) -> Result<HSTRING> {
        unsafe {
            let mut abi = null_mut();
            (self.vtable().GetRuntimeClassName)(self.as_raw(), &mut abi).ok()?;
            Ok(core::mem::transmute::<*mut c_void, HSTRING>(abi))
        }
    }

    /// Gets the trust level of the current object.
    pub fn GetTrustLevel(&self) -> Result<i32> {
        unsafe {
            let mut value = 0;
            (self.vtable().GetTrustLevel)(self.as_raw(), &mut value).ok()?;
            Ok(value)
        }
    }
}

#[doc(hidden)]
#[repr(C)]
pub struct IInspectable_Vtbl {
    pub base: IUnknown_Vtbl,
    pub GetIids: unsafe extern "system" fn(
        this: *mut c_void,
        count: *mut u32,
        values: *mut *mut GUID,
    ) -> HRESULT,
    pub GetRuntimeClassName:
        unsafe extern "system" fn(this: *mut c_void, value: *mut *mut c_void) -> HRESULT,
    pub GetTrustLevel: unsafe extern "system" fn(this: *mut c_void, value: *mut i32) -> HRESULT,
}

unsafe impl Interface for IInspectable {
    type Vtable = IInspectable_Vtbl;
    const IID: GUID = GUID::from_u128(0xaf86e2e0_b12d_4c6a_9c5a_d7aa65101e90);
    const INSPECTABLE: bool = true;
}

impl RuntimeType for IInspectable {
    const SIGNATURE: imp::ConstBuffer = imp::ConstBuffer::from_slice(b"cinterface(IInspectable)");
    const NAME: imp::ConstBuffer = imp::ConstBuffer::from_slice(b"Object");
}

impl RuntimeName for IInspectable {}

impl IInspectable_Vtbl {
    pub const fn new<Identity: IUnknownImpl, const OFFSET: isize>() -> Self {
        // A composable object's interfaces delegate to the outer object, if any.
        if Identity::COMPOSABLE {
            return Self {
                base: IUnknown_Vtbl::new::<Identity, OFFSET>(),
                GetIids: composable::GetIids::<Identity, OFFSET>,
                GetRuntimeClassName: composable::GetRuntimeClassName::<Identity, OFFSET>,
                GetTrustLevel: composable::GetTrustLevel::<Identity, OFFSET>,
            };
        }

        Self {
            base: IUnknown_Vtbl::new::<Identity, OFFSET>(),
            GetIids,
            GetRuntimeClassName: GetRuntimeClassName::<Identity::Identity>,
            GetTrustLevel: GetTrustLevel::<Identity, OFFSET>,
        }
    }

    /// The vtable of a composable object's inner non-delegating `IInspectable`.
    ///
    /// Like C++/WinRT, only `GetTrustLevel` delegates: the outer object may forward `GetIids` and
    /// `GetRuntimeClassName` to the inner object.
    pub const fn non_delegating<T: ComposableImpl, const OFFSET: isize>() -> Self {
        Self {
            base: IUnknown_Vtbl::non_delegating::<T, OFFSET>(),
            GetIids,
            GetRuntimeClassName: GetRuntimeClassName::<T::Identity>,
            GetTrustLevel: composable::GetTrustLevel::<T, OFFSET>,
        }
    }
}

unsafe extern "system" fn GetIids(
    _: *mut c_void,
    count: *mut u32,
    values: *mut *mut GUID,
) -> HRESULT {
    unsafe {
        if count.is_null() || values.is_null() {
            return imp::E_POINTER;
        }
        // Interface IDs are type-specific, so this does not need an instance pointer.
        *count = 0;
        *values = null_mut();
        HRESULT(0)
    }
}

unsafe extern "system" fn GetRuntimeClassName<T: RuntimeName>(
    _: *mut c_void,
    value: *mut *mut c_void,
) -> HRESULT {
    unsafe {
        if value.is_null() {
            return imp::E_POINTER;
        }

        let name = T::RUNTIME_CLASS_NAME;
        let name_str = core::str::from_utf8_unchecked(name.as_slice());
        *value = core::mem::transmute::<HSTRING, *mut c_void>(name_str.into());

        HRESULT(0)
    }
}

unsafe extern "system" fn GetTrustLevel<T: IUnknownImpl, const OFFSET: isize>(
    this: *mut c_void,
    value: *mut i32,
) -> HRESULT {
    unsafe {
        if value.is_null() {
            return imp::E_POINTER;
        }
        let this = (this as *mut *mut c_void).offset(OFFSET) as *mut T;
        (*this).GetTrustLevel(value)
    }
}

/// Like C++/WinRT, an aggregated object reports the outer object's interfaces and class name.
mod composable {
    use super::*;

    pub unsafe extern "system" fn GetIids<T: IUnknownImpl, const OFFSET: isize>(
        this: *mut c_void,
        count: *mut u32,
        values: *mut *mut GUID,
    ) -> HRESULT {
        unsafe {
            let object = (this as *mut *mut c_void).offset(OFFSET) as *mut T;
            match (*object).outer() {
                Some(outer) => (outer.vtable().GetIids)(outer.as_raw(), count, values),
                None => super::GetIids(this, count, values),
            }
        }
    }

    pub unsafe extern "system" fn GetRuntimeClassName<T: IUnknownImpl, const OFFSET: isize>(
        this: *mut c_void,
        value: *mut *mut c_void,
    ) -> HRESULT {
        unsafe {
            let object = (this as *mut *mut c_void).offset(OFFSET) as *mut T;
            match (*object).outer() {
                Some(outer) => (outer.vtable().GetRuntimeClassName)(outer.as_raw(), value),
                None => super::GetRuntimeClassName::<T::Identity>(this, value),
            }
        }
    }

    pub unsafe extern "system" fn GetTrustLevel<T: IUnknownImpl, const OFFSET: isize>(
        this: *mut c_void,
        value: *mut i32,
    ) -> HRESULT {
        unsafe {
            let object = (this as *mut *mut c_void).offset(OFFSET) as *mut T;
            match (*object).outer() {
                Some(outer) => (outer.vtable().GetTrustLevel)(outer.as_raw(), value),
                None => super::GetTrustLevel::<T, OFFSET>(this, value),
            }
        }
    }
}
