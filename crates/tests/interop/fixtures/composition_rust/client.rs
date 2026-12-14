use super::*;
use CompositionRust::*;
use Windows::Foundation::{IStringable, IStringable_Impl};
use core::ffi::c_void;
use core::ptr::{dangling_mut, null_mut};
use core::sync::atomic::{AtomicI32, Ordering};

static DERIVEDS: AtomicI32 = AtomicI32::new(0);

#[implement(IStringable, IBaseOverrides, Compose = true, TrustLevel = Full)]
struct Derived;

impl Derived {
    fn new() -> Self {
        DERIVEDS.fetch_add(1, Ordering::Relaxed);
        Self
    }
}

impl Drop for Derived {
    fn drop(&mut self) {
        DERIVEDS.fetch_sub(1, Ordering::Relaxed);
    }
}

impl IBaseOverrides_Impl for Derived_Impl {
    fn Value(&self) -> Result<i32> {
        Ok(42)
    }
}

impl IStringable_Impl for Derived_Impl {
    fn ToString(&self) -> Result<HSTRING> {
        Ok("Rust derived".into())
    }
}

#[implement(Compose = true)]
struct Plain;

pub fn test() -> Result<()> {
    assert_instances(0, 0)?;

    let base = Base::WithValue(5)?;
    assert_eq!(base.Describe()?, 5);
    assert_eq!(base.cast::<IUnknown>()?.as_raw(), base.as_raw());
    let inspectable: &IInspectable = (&base).into();
    assert_eq!(inspectable.GetRuntimeClassName()?, "CompositionRust.Base");
    assert_eq!(inspectable.GetTrustLevel()?, 1);
    assert_instances(1, 0)?;
    drop(base);
    assert_instances(0, 0)?;

    for keep_base in [true, false] {
        let base = Base::WithValue_compose(7, Derived::new())?;
        assert_eq!(base.Describe()?, 42);
        assert_eq!(base.Doubled()?, 14);
        let derived = base.cast::<IStringable>()?;
        assert_eq!(derived.ToString()?, "Rust derived");
        assert_eq!(
            base.cast::<IUnknown>()?.as_raw(),
            derived.cast::<IUnknown>()?.as_raw()
        );
        assert_eq!(derived.cast::<IBase>()?.as_raw(), base.as_raw());
        let inspectable: &IInspectable = (&base).into();
        assert_eq!(
            inspectable.GetRuntimeClassName()?,
            "Windows.Foundation.IStringable"
        );
        assert_eq!(inspectable.GetTrustLevel()?, 2);

        if keep_base {
            drop(derived);
            assert_instances(1, 1)?;
            assert_eq!(base.Describe()?, 42);
            drop(base);
        } else {
            drop(base);
            assert_instances(1, 1)?;
            assert_eq!(derived.cast::<Base>()?.Describe()?, 42);
            drop(derived);
        }
        assert_instances(0, 0)?;
    }

    let base = Base::WithValue_compose(9, Plain)?;
    assert_eq!(base.Describe()?, 9);
    assert!(base.cast::<IStringable>().is_err());
    drop(base);
    assert_instances(0, 0)?;

    assert_eq!(
        Base::WithValue_compose(-1, Derived::new())
            .unwrap_err()
            .code(),
        E_INVALIDARG
    );
    assert_instances(0, 0)?;
    assert_eq!(
        Base::WithValue_compose(-2, Derived::new())
            .unwrap_err()
            .code(),
        E_FAIL
    );
    assert_instances(0, 0)?;
    test_factory_abi()
}

#[track_caller]
fn assert_instances(bases: i32, derived: i32) -> Result<()> {
    assert_eq!(Base::Instances()?, bases);
    assert_eq!(DERIVEDS.load(Ordering::Relaxed), derived);
    Ok(())
}

fn test_factory_abi() -> Result<()> {
    let factory = factory::<Base, IBaseFactory>()?;
    let call = factory.vtable().WithValue;
    let sentinel = dangling_mut::<c_void>();
    let mut inner = sentinel;
    let mut result = sentinel;
    unsafe {
        assert_eq!(
            call(factory.as_raw(), -1, null_mut(), null_mut(), &mut result),
            E_POINTER
        );
        assert!(result.is_null());
        assert_eq!(
            call(factory.as_raw(), -1, null_mut(), &mut inner, null_mut()),
            E_POINTER
        );
        assert!(inner.is_null());

        inner = sentinel;
        result = sentinel;
        assert_eq!(
            call(factory.as_raw(), -2, null_mut(), &mut inner, &mut result),
            E_FAIL
        );
        assert!(inner.is_null() && result.is_null());
        assert_instances(0, 0)?;

        let (outer, slot) = Derived::compose(Derived::new());
        call(
            factory.as_raw(),
            11,
            outer.as_raw(),
            (&raw mut *slot).cast(),
            &mut result,
        )
        .ok()?;
        let inner = slot.as_ref().unwrap().clone();
        let base = Base::from_raw(result);
        assert_eq!(inner.cast::<IUnknown>()?.as_raw(), inner.as_raw());
        assert_ne!(inner.as_raw(), outer.cast::<IUnknown>()?.as_raw());
        assert_eq!(inner.GetRuntimeClassName()?, "CompositionRust.Base");
        assert_eq!(inner.GetTrustLevel()?, 1);
        assert_ne!(
            inner.cast::<IBaseOverrides>()?.as_raw(),
            outer.cast::<IBaseOverrides>()?.as_raw()
        );
        let mut iids = null_mut();
        let mut count = 0;
        (inner.vtable().GetIids)(inner.as_raw(), &mut count, &mut iids).ok()?;
        let iids = Array::<GUID>::from_raw_parts(iids, count);
        assert!(iids.contains(&IBase::IID));
        let mut queried = null_mut();
        assert_eq!(inner.query(&DYNAMIC_CAST_IID, &mut queried), E_NOINTERFACE);
        assert!(inner.cast::<IAgileObject>().is_err());
        assert!(inner.cast::<IWeakReferenceSource>().is_err());
        assert!(inner.cast::<IStringable>().is_err());
        assert_eq!(base.Describe()?, 42);
        drop(inner);
        drop(outer);
        assert_instances(1, 1)?;
        drop(base);
        assert_instances(0, 0)?;
    }
    Ok(())
}
