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

pub(crate) unsafe extern "system" fn empty_iids(
    _: *mut c_void,
    count: *mut u32,
    values: *mut *mut GUID,
) -> HRESULT {
    unsafe {
        if count.is_null() || values.is_null() {
            return imp::E_POINTER;
        }
        *count = 0;
        *values = null_mut();
        HRESULT(0)
    }
}

pub(crate) unsafe fn write_runtime_name(name: &str, value: *mut *mut c_void) -> HRESULT {
    unsafe {
        if value.is_null() {
            return imp::E_POINTER;
        }
        *value = core::mem::transmute::<HSTRING, *mut c_void>(name.into());
        HRESULT(0)
    }
}

pub(crate) unsafe fn write_iids(iids: &[GUID], count: *mut u32, values: *mut *mut GUID) -> HRESULT {
    unsafe {
        let status = empty_iids(null_mut(), count, values);
        #[cfg(windows)]
        if status.is_ok() && !iids.is_empty() {
            (*values, *count) = Array::<GUID>::from_slice(iids).into_abi();
        }
        #[cfg(not(windows))]
        let _ = iids;
        status
    }
}

impl IInspectable_Vtbl {
    pub const fn new<Identity: IUnknownImpl, const OFFSET: isize>() -> Self {
        unsafe fn owner<T, const OFFSET: isize>(this: *mut c_void) -> *mut T {
            unsafe { this.cast::<*mut c_void>().offset(OFFSET).cast() }
        }
        unsafe extern "system" fn GetIids<T: IUnknownImpl, const OFFSET: isize>(
            this: *mut c_void,
            count: *mut u32,
            values: *mut *mut GUID,
        ) -> HRESULT {
            unsafe {
                if let Some(outer) = (*owner::<T, OFFSET>(this)).controlling_outer() {
                    return (outer.vtable().GetIids)(outer.as_raw(), count, values);
                }
                write_iids(T::COMPOSABLE_IIDS, count, values)
            }
        }
        unsafe extern "system" fn GetRuntimeClassName<T: RuntimeName>(
            _: *mut c_void,
            value: *mut *mut c_void,
        ) -> HRESULT {
            unsafe {
                let name = T::RUNTIME_CLASS_NAME;
                write_runtime_name(core::str::from_utf8_unchecked(name.as_slice()), value)
            }
        }
        unsafe extern "system" fn GetComposableClassName<T: IUnknownImpl, const OFFSET: isize>(
            this: *mut c_void,
            value: *mut *mut c_void,
        ) -> HRESULT {
            unsafe {
                let this = &*owner::<T, OFFSET>(this);
                if let Some(outer) = this.controlling_outer() {
                    return (outer.vtable().GetRuntimeClassName)(outer.as_raw(), value);
                }
                write_runtime_name(this.composable_class_name(), value)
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
                let this = &*owner::<T, OFFSET>(this);
                if T::COMPOSABLE {
                    if let Some(outer) = this.controlling_outer() {
                        return (outer.vtable().GetTrustLevel)(outer.as_raw(), value);
                    }
                }
                this.GetTrustLevel(value)
            }
        }
        Self {
            base: IUnknown_Vtbl::new::<Identity, OFFSET>(),
            GetIids: if Identity::COMPOSABLE {
                GetIids::<Identity, OFFSET>
            } else {
                empty_iids
            },
            GetRuntimeClassName: if Identity::COMPOSABLE {
                GetComposableClassName::<Identity, OFFSET>
            } else {
                GetRuntimeClassName::<Identity::Identity>
            },
            GetTrustLevel: GetTrustLevel::<Identity, OFFSET>,
        }
    }
}
