//! Build list of the component "data transport": which files belong to it, and what the rest
//! of the crate may use. Neither interface nor implementation - a change here means the wiring
//! changed (an implementation added, removed or exported).
//!
//! File-name rule in `psu_data_transport/` (see ARCHITECTURE.md):
//! - `*_ifc.rs`: an interface - declarations only; listed with `interface_mod!`, which makes
//!   the compiler refuse a function body in the file.
//! - `*_impl.rs`: one implementation of an interface - listed with a plain `mod`, private, so
//!   the crate reaches only the factory functions exported below.

//**************************************************************
// interface_mod
//**************************************************************
/// Lists an interface file and checks, at compile time, that it holds declarations only
/// (`crate::ifc_check`): a function body in the file is a compile error.
macro_rules! interface_mod {
    ($name:ident) => {
        mod $name;
        const _: () = assert!(
            crate::ifc_check::declarations_only(include_str!(concat!(
                "psu_data_transport/",
                stringify!($name),
                ".rs"
            ))),
            concat!(
                "interface file psu_data_transport/",
                stringify!($name),
                ".rs holds a function body: an *_ifc.rs file declares, the *_impl.rs files implement"
            )
        );
    };
}
// interface_mod END *******************************************

interface_mod!(transport_ifc);

mod serial_ka3005p_impl;

pub use transport_ifc::IPsuDataTransport;

pub(crate) use serial_ka3005p_impl::{open_serial_ka3005p, serial_ka3005p_from_serial};

//**************************************************************
// TEST Mode only
//**************************************************************

#[cfg(test)]
mod fake_impl;

#[cfg(test)]
pub(crate) use fake_impl::{new_fake, SharedFakePsuState};
