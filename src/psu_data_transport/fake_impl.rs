//! IMPLEMENTATION file (`*_impl.rs`) of the interface in `transport_ifc.rs`: a stand-in that
//! plays scripted answers, for host tests without a supply. Compiled for `cargo test` only
//! (`#[cfg(test)]` in `../psu_data_transport.rs`), never part of a release.
//!
//! The type is private to this file; tests get it through the factory [`new_fake`], as the
//! interface.

use super::transport_ifc::IPsuDataTransport;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

/// What a fake shares with its test: the script it plays and what it received.
#[derive(Default)]
pub(crate) struct FakePsuState {
    /// Expected commands, in order, each with the bytes the supply answers.
    pub script: VecDeque<(&'static str, &'static [u8])>,
    /// Every command received, in order.
    pub sent: Vec<String>,
}

/// The state, shared between the fake (owned by the `PowerSupply`) and the test.
pub(crate) type SharedFakePsuState = Arc<Mutex<FakePsuState>>;

//**************************************************************
// FakePsuImpl
//**************************************************************
/// Plays a script of `(command, answer)` pairs. A command that differs from the next one in the
/// script, or comes when the script is used up, panics - which fails the test.
struct FakePsuImpl {
    state: SharedFakePsuState,
}

impl IPsuDataTransport for FakePsuImpl {
    fn exchange(&mut self, command: &str) -> anyhow::Result<Vec<u8>> {
        let mut st = self.state.lock().unwrap();
        st.sent.push(command.to_string());
        let (expected, answer) = st
            .script
            .pop_front()
            .unwrap_or_else(|| panic!("FakePsuImpl: unexpected command {command:?}"));
        assert_eq!(command, expected, "FakePsuImpl: wrong command");
        Ok(answer.to_vec())
    }
}
// FakePsuImpl END *********************************************

//**************************************************************
// new_fake
//**************************************************************
/// Factory: a fake that plays `script`, and the state the test checks afterwards.
pub(crate) fn new_fake(
    script: &[(&'static str, &'static [u8])],
) -> (Box<dyn IPsuDataTransport>, SharedFakePsuState) {
    let state: SharedFakePsuState = Arc::new(Mutex::new(FakePsuState {
        script: script.iter().copied().collect(),
        sent: Vec::new(),
    }));
    (
        Box::new(FakePsuImpl {
            state: state.clone(),
        }),
        state,
    )
}
// new_fake END ************************************************
