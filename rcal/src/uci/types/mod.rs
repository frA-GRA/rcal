//! Namespace for all generated OMS UCI types.
//!
//! Message types are in the form [`crate::uci::types::SystemStatusMT_`] but the associated
//! trait [`crate::uci::types::SystemStatusMT`] should be used everywhere except when creating a message.
//!
//! Optionally, extension traits can be added which add static, predefined methods
//! to a type. Useful for returning strings that combine multiple elements, etc.

include!(concat!(env!("OUT_DIR"), "/uci_types/mod.rs"));

pub mod security_info_ext;
pub use security_info_ext::SecurityInformationExt;
