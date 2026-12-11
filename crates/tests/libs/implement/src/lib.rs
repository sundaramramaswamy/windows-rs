#![cfg(windows)]
#![doc = include_str!("../../../../libs/implement/readme.md")]
//!
//! A composable object's inner non-delegating `IInspectable` must be owned by its outer object
//! alone, so only `unsafe` code may create it:
//!
//! ```compile_fail,E0133
//! use windows_collections::*;
//! use windows_core::*;
//!
//! #[implement(IIterable<i32>, Composable = true)]
//! struct Base;
//! impl IIterable_Impl<i32> for Base_Impl {
//!     fn First(&self) -> Result<IIterator<i32>> {
//!         Err(Error::empty())
//!     }
//! }
//!
//! let mut inner = None;
//! let _: IIterable<i32> = ComObject::aggregate(Base, Default::default(), (&mut inner).into()).unwrap();
//! ```
//!
//! ```compile_fail,E0133
//! use windows_collections::*;
//! use windows_core::*;
//!
//! #[implement(IIterable<i32>, Composable = true)]
//! struct Base;
//! impl IIterable_Impl<i32> for Base_Impl {
//!     fn First(&self) -> Result<IIterator<i32>> {
//!         Err(Error::empty())
//!     }
//! }
//!
//! let _: IInspectable = ComObject::new(Base).as_non_delegating().to_owned();
//! ```

#[expect(nonstandard_style, clippy::missing_safety_doc)]
mod bindings {
    include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
}

pub use bindings::*;
