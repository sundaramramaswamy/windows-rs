use super::*;
use CompositionRust::*;
use core::sync::atomic::{AtomicI32, Ordering};

static BASES: AtomicI32 = AtomicI32::new(0);

#[implement(IBase, IBaseOverrides, IBaseProtected, Composable = true, TrustLevel = Partial)]
struct RustBase(i32);

impl Drop for RustBase {
    fn drop(&mut self) {
        BASES.fetch_sub(1, Ordering::Relaxed);
    }
}

impl IBase_Impl for RustBase_Impl {
    fn Describe(&self) -> Result<i32> {
        self.as_base().as_interface::<Base>().Value()
    }
}

impl IBaseOverrides_Impl for RustBase_Impl {
    fn Value(&self) -> Result<i32> {
        Ok(self.0)
    }
}

impl IBaseProtected_Impl for RustBase_Impl {
    fn Doubled(&self) -> Result<i32> {
        Ok(self.0 * 2)
    }
}

#[implement(IActivationFactory, IBaseFactory, IBaseStatics)]
struct Factory;

impl IActivationFactory_Impl for Factory_Impl {
    fn ActivateInstance(&self) -> Result<IInspectable> {
        Err(E_NOTIMPL.into())
    }
}

impl IBaseFactory_Impl for Factory_Impl {
    unsafe fn WithValue(
        &self,
        value: i32,
        outer: Ref<'_, IInspectable>,
        inner: OutRef<'_, IInspectable>,
    ) -> Result<Base> {
        if value == -1 || value > i32::MAX / 2 {
            return Err(E_INVALIDARG.into());
        }
        BASES.fetch_add(1, Ordering::Relaxed);
        let base = unsafe { RustBase(value).into_composable(outer, inner) }?;
        if value < 0 {
            return Err(E_FAIL.into());
        }
        Ok(base)
    }
}

impl IBaseStatics_Impl for Factory_Impl {
    fn Instances(&self) -> Result<i32> {
        Ok(BASES.load(Ordering::Relaxed))
    }
}

pub fn factory(name: &str) -> Option<IActivationFactory> {
    (name == <Base as RuntimeName>::NAME).then(|| Factory.into())
}
