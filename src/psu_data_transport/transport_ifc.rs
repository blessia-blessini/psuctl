//! INTERFACE file (`*_ifc.rs`): declarations only, no function body - the compiler checks it
//! (`interface_mod!` in `../psu_data_transport.rs`). As a header is in C.
//!
//! The interface between [`crate::PowerSupply`] and the supply: the only way the library talks
//! to a power supply. Implementations are in the `*_impl.rs` files next to this one, or in the
//! code of a user of the library.

//**************************************************************
// IPsuDataTransport
//**************************************************************
/// Carries one command to the supply and brings back its complete answer.
///
/// This is the communication line to the supply, not an abstraction of the supply itself: it
/// knows nothing of voltage, current or status. An implementation lets psuctl reach a
/// KA3005P-compatible supply another way; it does not make psuctl drive a supply with another
/// command language.
///
/// [`PowerSupply`](crate::PowerSupply) knows *what* to transmit (`VSET1:5.00`, `STATUS?`) and how
/// to read the answers; an implementation of this interface knows *how* the bytes travel (a
/// serial port, a network bridge, a simulated supply) and when an answer is complete.
///
/// psuctl's own implementation is the serial port that [`PowerSupply::new`](crate::PowerSupply::new)
/// opens. To use your own, implement this interface and pass it to
/// [`PowerSupply::new_from_transport`](crate::PowerSupply::new_from_transport), which shows an
/// example.
///
/// The marker `Send` (no methods) is required so that a `PowerSupply` can be moved to another
/// thread.
pub trait IPsuDataTransport: Send {
    /// Transmit `command` (ASCII, no terminator) and return every byte the supply answered;
    /// empty if it answered nothing (commands like `OUT1` never answer, queries like `VOUT1?`
    /// do).
    ///
    /// Errors: the command could not be transmitted completely, or the transport failed.
    fn exchange(&mut self, command: &str) -> anyhow::Result<Vec<u8>>;
}
// IPsuDataTransport END ***************************************
