#[cfg(all(not(feature = "vhs"), not(target_arch = "wasm32")))]
pub mod fs;
#[cfg(feature = "vhs")]
pub mod vhs;
#[cfg(all(not(feature = "vhs"), target_arch = "wasm32"))]
pub mod web;
