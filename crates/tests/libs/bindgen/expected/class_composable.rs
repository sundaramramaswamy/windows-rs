#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Base(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    Base,
    windows_core::IUnknown,
    windows_core::IInspectable,
    IBase
);
impl Base {
    pub fn new() -> windows_core::Result<Self> {
        Self::IBaseFactory(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateInstance)(
                windows_core::Interface::as_raw(this),
                core::ptr::null_mut(),
                &mut None::<windows_core::IInspectable> as *mut _ as _,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn compose<T>(compose: T) -> windows_core::Result<Self>
    where
        T: windows_core::Compose,
    {
        Self::IBaseFactory(|this| unsafe {
            let (derived__, base__) = windows_core::Compose::compose(compose);
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateInstance)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(&derived__),
                base__ as *mut _ as _,
                &mut result__,
            )
            .ok()?;
            let _ = &derived__;
            windows_core::imp::from_abi(result__)
        })
    }
    fn IBaseFactory<R, F: FnOnce(&IBaseFactory) -> windows_core::Result<R>>(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<Base, IBaseFactory> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for Base {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IBase>();
}
unsafe impl windows_core::Interface for Base {
    type Vtable = <IBase as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IBase as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for Base {
    const NAME: &'static str = "Test.Base";
}
windows_core::imp::define_winrt_interface!(
    IBase,
    IBase_Vtbl,
    0x5fa5f341_e06d_51b0_b307_c25adde80bc2,
    b"Test.IBase"
);
windows_core::imp::interface_hierarchy!(IBase, windows_core::IUnknown, windows_core::IInspectable);
impl windows_core::RuntimeName for IBase {
    const NAME: &'static str = "Test.IBase";
}
pub trait IBase_Impl: windows_core::IUnknownImpl {}
impl IBase_Vtbl {
    pub const fn new<Identity: IBase_Impl, const OFFSET: isize>() -> Self {
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IBase as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IBase_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IBaseFactory,
    IBaseFactory_Vtbl,
    0x6550eb04_9c9a_58cf_a6ac_dabfd4cc0be8,
    b"Test.IBaseFactory"
);
impl windows_core::RuntimeName for IBaseFactory {
    const NAME: &'static str = "Test.IBaseFactory";
}
pub trait IBaseFactory_Impl: windows_core::IUnknownImpl {
    #[doc = " # Safety"]
    #[doc = ""]
    #[doc = " If `outer` is not null, it must own the reference written to `inner`,"]
    #[doc = " release it only when it is destroyed, and not share it."]
    unsafe fn CreateInstance(
        &self,
        outer: windows_core::Ref<windows_core::IInspectable>,
        inner: windows_core::OutRef<windows_core::IInspectable>,
    ) -> windows_core::Result<Base>;
}
impl IBaseFactory_Vtbl {
    pub const fn new<Identity: IBaseFactory_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn CreateInstance<
            Identity: IBaseFactory_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            outer: *mut core::ffi::c_void,
            inner: *mut *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IBaseFactory_Impl::CreateInstance(
                    this,
                    core::mem::transmute_copy(&outer),
                    core::mem::transmute_copy(&inner),
                ) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            CreateInstance: CreateInstance::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IBaseFactory as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IBaseFactory_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateInstance: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
