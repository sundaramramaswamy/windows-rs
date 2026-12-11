use super::*;
use CompositionRust::*;
use Windows::Foundation::IStringable;
use std::sync::atomic::{AtomicI32, Ordering};

pub fn factory(name: &str) -> Option<IActivationFactory> {
    match name {
        "CompositionRust.Base" => Some(BaseFactory.into()),
        _ => None,
    }
}

static INSTANCES: AtomicI32 = AtomicI32::new(0);

// A composable base class: each client's derived object aggregates it.
#[implement(
    CompositionRust::Base,
    IBaseOverrides,
    IBaseProtected,
    Composable = true
)]
struct Base(i32);

impl Base {
    fn new(value: i32) -> Self {
        INSTANCES.fetch_add(1, Ordering::Relaxed);
        Self(value)
    }
}

impl Drop for Base {
    fn drop(&mut self) {
        INSTANCES.fetch_sub(1, Ordering::Relaxed);
    }
}

impl IBase_Impl for Base_Impl {
    fn Value(&self) -> Result<i32> {
        Ok(self.0)
    }

    // Dispatches to a derived class's override, if any, through the outer object.
    fn Describe(&self) -> Result<HSTRING> {
        let this: CompositionRust::Base = self.as_interface::<IUnknown>().cast()?;
        let name = this.Name()?.to_string_lossy();
        Ok(format!("{name}({})", self.0).into())
    }

    fn Stringify(&self) -> Result<HSTRING> {
        match self.as_interface::<IUnknown>().cast::<IStringable>() {
            Ok(stringable) => stringable.ToString(),
            Err(_) => Ok(HSTRING::new()),
        }
    }
}

impl IBaseOverrides_Impl for Base_Impl {
    fn Name(&self) -> Result<HSTRING> {
        Ok("Base".into())
    }
}

impl IBaseProtected_Impl for Base_Impl {
    fn Doubled(&self) -> Result<i32> {
        Ok(self.0 * 2)
    }
}

#[implement(IActivationFactory, IBaseFactory, IBaseStatics)]
struct BaseFactory;

impl IActivationFactory_Impl for BaseFactory_Impl {
    fn ActivateInstance(&self) -> Result<IInspectable> {
        Err(E_NOTIMPL.into())
    }
}

impl IBaseFactory_Impl for BaseFactory_Impl {
    unsafe fn CreateInstance(
        &self,
        outer: Ref<IInspectable>,
        inner: OutRef<IInspectable>,
    ) -> Result<CompositionRust::Base> {
        // SAFETY: this method's caller upholds the same ownership contract as `aggregate`.
        unsafe { ComObject::aggregate(Base::new(0), outer, inner) }
    }

    unsafe fn WithValue(
        &self,
        value: i32,
        outer: Ref<IInspectable>,
        inner: OutRef<IInspectable>,
    ) -> Result<CompositionRust::Base> {
        // SAFETY: this method's caller upholds the same ownership contract as `aggregate`.
        unsafe { ComObject::aggregate(Base::new(value), outer, inner) }
    }
}

impl IBaseStatics_Impl for BaseFactory_Impl {
    fn Instances(&self) -> Result<i32> {
        Ok(INSTANCES.load(Ordering::Relaxed))
    }
}
