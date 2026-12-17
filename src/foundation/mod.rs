//! Leaf layer of UnionAgent.
//!
//! Nothing in this directory may depend on the agent loop, session store,
//! tool registry, extension runtime, or a UI surface. The crate root
//! re-exports each module at its historical path (`crate::sse`,
//! `crate::error`, …) so existing call sites stay valid.
//!
//! [`provider_metadata`] is here because its only in-crate type dependency
//! is [`input::InputType`]. [`error`] reads that catalog for auth hints.

mod input;

#[doc(hidden)]
pub mod dialects;
#[doc(hidden)]
pub mod error;
#[doc(hidden)]
pub mod file_identity;
#[doc(hidden)]
pub mod file_lock;
#[doc(hidden)]
pub mod markdown_rich;
#[doc(hidden)]
pub mod platform;
#[doc(hidden)]
pub mod provider_metadata;
#[doc(hidden)]
pub mod sse;
#[doc(hidden)]
pub mod token_count;

pub use input::InputType;
