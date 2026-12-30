//! Rust port of horstoeko/zugferd: build, read and validate ZUGFeRD and Factur-X invoices in Cross Industry Invoice XML.
//!
//! Upstream: <https://github.com/horstoeko/zugferd>
//!
//! ```
//! assert_eq!(laravel_rust_zugferd::version(), env!("CARGO_PKG_VERSION"));
//! ```
#![forbid(unsafe_code)]
#![deny(missing_docs)]

/// The version of this crate.
///
/// ```
/// assert!(!laravel_rust_zugferd::version().is_empty());
/// ```
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::version(), env!("CARGO_PKG_VERSION"));
    }
}

mod profile;
pub use profile::Profile;

mod xml;
pub use xml::*;
mod decimal;
pub use decimal::format_decimal;
mod builder;
pub use builder::*;

/// Optional Laravel for Rust bindings for the XML service.
#[cfg(feature = "laravel")]
pub mod adapter;

/// Factur-X and XRechnung PDF attachments.
pub mod pdf;
