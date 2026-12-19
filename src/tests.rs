//! Unit tests of the library, compiled for `cargo test` only (`#[cfg(test)] mod tests;` in
//! `lib.rs`): the flag and command encoding, the protocol on the scripted fake transport, and
//! the interface-file check. The serial implementation has its tests in its own file.

use super::*;

#[test]
fn test_channel1_status() {
    assert_eq!(Mode::Cc, Flags::new(0).channel1);
    assert_eq!(Mode::Cv, Flags::new(1).channel1);
}

#[test]
fn test_channel2_status() {
    assert_eq!(Mode::Cc, Flags::new(0).channel2);
    assert_eq!(Mode::Cv, Flags::new(2).channel2);
}

#[test]
fn test_beep_status() {
    assert_eq!(Switch::Off, Flags::new(0).beep);
    assert_eq!(Switch::On, Flags::new(16).beep);
}

#[test]
#[allow(deprecated)] // the deprecated field keeps its decoding
fn test_lock_status() {
    assert_eq!(Lock::Unlocked, Flags::new(0).lock);
    assert_eq!(Lock::Locked, Flags::new(32).lock);
}

#[test]
fn test_output_status() {
    assert_eq!(Switch::Off, Flags::new(0).output);
    assert_eq!(Switch::On, Flags::new(64).output);
}

#[test]
fn test_output_vset() {
    // PSU is picky on the number of decimal places.
    assert_eq!(
        String::from(Command::Voltage(3.123)),
        "VSET1:3.12".to_string()
    );
    assert_eq!(
        String::from(Command::Voltage(1.500)),
        "VSET1:1.50".to_string()
    );
    assert_eq!(
        String::from(Command::Voltage(4.999)),
        "VSET1:5.00".to_string()
    );
    assert_eq!(
        String::from(Command::Voltage(4.0)),
        "VSET1:4.00".to_string()
    );
}

#[test]
fn test_output_iset() {
    // PSU is picky on the number of decimal places.
    assert_eq!(
        String::from(Command::Current(3.123)),
        "ISET1:3.123".to_string()
    );
    assert_eq!(
        String::from(Command::Current(1.500)),
        "ISET1:1.500".to_string()
    );
    assert_eq!(
        String::from(Command::Current(4.99999)),
        "ISET1:5.000".to_string()
    );
    assert_eq!(
        String::from(Command::Current(4.0)),
        "ISET1:4.000".to_string()
    );
}

use crate::psu_data_transport::{new_fake, SharedFakePsuState};

//**************************************************************
// fake_supply
//**************************************************************
/// A supply whose data transport is the scripted fake (`fake_impl.rs`) playing `script`.
fn fake_supply(script: &[(&'static str, &'static [u8])]) -> (PowerSupply, SharedFakePsuState) {
    let (transport, state) = new_fake(script);
    (PowerSupply::new_from_transport(transport), state)
}
// fake_supply END *********************************************

#[test]
#[allow(deprecated)]
fn test_old_name_ka3005p_still_works() {
    // Code written for 0.7 (`Ka3005p`) compiles, with a deprecation warning.
    let (supply, _) = fake_supply(&[]);
    let old_name: Ka3005p = supply;
    let _same_type: PowerSupply = old_name;
}

/// Answers of a supply set to 5 V / 1 A, output on, CV, measuring 4.99 V / 0.123 A.
/// Flags 0x51 = channel 1 CV (0x01) + beep (0x10) + output on (0x40).
const STATUS_SCRIPT: [(&str, &[u8]); 5] = [
    ("STATUS?", &[0x51]),
    ("VOUT1?", b"04.99"),
    ("IOUT1?", b"0.123"),
    ("VSET1?", b"05.00"),
    ("ISET1?", b"1.000"),
];

#[test]
fn test_status_reads_all_five_answers() {
    let (mut supply, state) = fake_supply(&STATUS_SCRIPT);
    let status = supply.status().unwrap();
    assert_eq!(status.flags.channel1, Mode::Cv);
    assert_eq!(status.flags.channel2, Mode::Cc);
    assert_eq!(status.flags.beep, Switch::On);
    assert_eq!(status.flags.output, Switch::On);
    assert_eq!(status.voltage, 4.99);
    assert_eq!(status.current, 0.123);
    assert_eq!(status.set_voltage, 5.0);
    assert_eq!(status.set_current, 1.0);
    let st = state.lock().unwrap();
    assert_eq!(st.sent, ["STATUS?", "VOUT1?", "IOUT1?", "VSET1?", "ISET1?"]);
    assert!(st.script.is_empty(), "not every scripted command was sent");
}

#[test]
fn test_non_printable_bytes_are_dropped() {
    // Bytes outside printable ASCII are dropped before the answer is parsed.
    let (mut supply, _) = fake_supply(&[("IOUT1?", b"\x000.250\r\n")]);
    assert_eq!(supply.read_measured_current().unwrap(), 0.25);
}

#[test]
fn test_set_values_are_read() {
    let (mut supply, _) = fake_supply(&[("VSET1?", b"03.30"), ("ISET1?", b"0.500")]);
    assert_eq!(supply.read_set_voltage().unwrap(), 3.3);
    assert_eq!(supply.read_set_current().unwrap(), 0.5);
}

#[test]
fn test_output_enable_is_one_query() {
    // The scripted fake fails the test on any further query: one value, one round trip.
    let (mut supply, state) = fake_supply(&[("STATUS?", b"\x40")]);
    assert!(supply.read_output_enable().unwrap());
    assert_eq!(state.lock().unwrap().sent, ["STATUS?"]);
    let (mut supply, _) = fake_supply(&[("STATUS?", b"\x11")]);
    assert!(!supply.read_output_enable().unwrap());
}

/// The four bytes read from a KA3005P (firmware V6.1) with the protections off, with
/// over current protection on, with over voltage protection on, and with both on.
#[test]
fn test_protection_status() {
    for (byte, ocp, ovp) in [
        (0x12, Switch::Off, Switch::Off),
        (0x32, Switch::On, Switch::Off),
        (0x92, Switch::Off, Switch::On),
        (0xb2, Switch::On, Switch::On),
    ] {
        let flags = Flags::new(byte);
        assert_eq!((flags.ocp, flags.ovp), (ocp, ovp), "byte {byte:#04x}");
        // The other flags are the same in all four: beep on, output off.
        assert_eq!((flags.beep, flags.output), (Switch::On, Switch::Off));
    }
}

#[test]
fn test_mode_is_none_while_the_output_is_off() {
    // 0x42 was read from a KA3005P with a load at the current limit: output on, CC.
    assert_eq!(Flags::new(0x42).mode(Channel::One), Some(Mode::Cc));
    assert_eq!(Flags::new(0x42).mode(Channel::Two), Some(Mode::Cv));
    assert_eq!(Flags::new(0x41).mode(Channel::One), Some(Mode::Cv));
    // Output off: no mode, whatever the mode bits say.
    for byte in [0x00, 0x01, 0x02, 0x12] {
        assert_eq!(
            Flags::new(byte).mode(Channel::One),
            None,
            "byte {byte:#04x}"
        );
        assert_eq!(
            Flags::new(byte).mode(Channel::Two),
            None,
            "byte {byte:#04x}"
        );
    }
}

#[test]
fn test_status_line() {
    let (mut supply, _) = fake_supply(&STATUS_SCRIPT);
    assert_eq!(
        supply.status().unwrap().to_string(),
        "Voltage:  4.99 ( 5.00), Current: 0.123 (1.000), CH1: Cv, Beep: On, Output: On, OCP: Off, OVP: Off"
    );
    // Output off, both protections on (0xb2): the mode is OutputOFF.
    let (mut supply, _) = fake_supply(&[
        ("STATUS?", &[0xb2]),
        ("VOUT1?", b"00.00"),
        ("IOUT1?", b"0.000"),
        ("VSET1?", b"03.00"),
        ("ISET1?", b"0.500"),
    ]);
    assert_eq!(
        supply.status().unwrap().to_string(),
        "Voltage:  0.00 ( 3.00), Current: 0.000 (0.500), CH1: OutputOFF, Beep: On, Output: Off, OCP: On, OVP: On"
    );
}

#[test]
fn test_channel_status_asks_for_that_channel() {
    let (mut supply, state) = fake_supply(&[
        ("STATUS?", &[0x41]),
        ("VOUT2?", b"11.90"),
        ("IOUT2?", b"1.000"),
        ("VSET2?", b"12.00"),
        ("ISET2?", b"1.000"),
    ]);
    let two = supply.read_channel_status(Channel::Two).unwrap();
    assert_eq!(two.channel, Channel::Two);
    assert_eq!(two.mode, Some(Mode::Cc));
    assert_eq!(
        (two.voltage, two.current, two.set_voltage, two.set_current),
        (11.9, 1.0, 12.0, 1.0)
    );
    assert_eq!(
        two.to_string(),
        "Voltage: 11.90 (12.00), Current: 1.000 (1.000), CH2: Cc"
    );
    assert_eq!(
        state.lock().unwrap().sent,
        ["STATUS?", "VOUT2?", "IOUT2?", "VSET2?", "ISET2?"]
    );
}

#[test]
fn test_channels_come_from_the_model_name_and_are_asked_once() {
    let (mut supply, state) = fake_supply(&[("*IDN?", b"KORAD KA3005P V6.1 SN:00000000")]);
    assert_eq!(supply.channels().unwrap(), [Channel::One]);
    assert_eq!(supply.channels().unwrap(), [Channel::One]);
    assert_eq!(state.lock().unwrap().sent, ["*IDN?"]);

    let (mut supply, _) = fake_supply(&[("*IDN?", b"KORAD KA3305P V5.5 SN:00000000")]);
    assert_eq!(supply.channels().unwrap(), [Channel::One, Channel::Two]);
}

//**************************************************************
// FailsOnceTransport
//**************************************************************
/// A data transport whose first exchange fails (as a port error would); after that it
/// answers `*IDN?` as a two-channel supply.
struct FailsOnceTransport {
    failed: bool,
}

impl IPsuDataTransport for FailsOnceTransport {
    fn exchange(&mut self, command: &str) -> anyhow::Result<Vec<u8>> {
        if !self.failed {
            self.failed = true;
            anyhow::bail!("the port failed");
        }
        assert_eq!(command, "*IDN?");
        Ok(b"KORAD KA3305P V5.5 SN:00000000".to_vec())
    }
}
// FailsOnceTransport END ***************************************

#[test]
fn test_a_transport_error_is_returned_and_not_remembered_as_one_channel() {
    let mut supply =
        PowerSupply::new_from_transport(Box::new(FailsOnceTransport { failed: false }));
    let err = supply.status_report().unwrap_err();
    assert!(err.to_string().contains("the port failed"), "{err}");
    // The failure was not taken for "one channel": the next call asks again.
    assert_eq!(supply.channels().unwrap(), [Channel::One, Channel::Two]);
}

#[test]
fn test_a_supply_that_does_not_identify_itself_has_one_channel() {
    // No answer to *IDN?: no model name, so one channel, and the report still works.
    let (mut supply, state) = fake_supply(&[
        ("*IDN?", b""),
        ("STATUS?", &[0x51]),
        ("VOUT1?", b"04.99"),
        ("IOUT1?", b"0.123"),
        ("VSET1?", b"05.00"),
        ("ISET1?", b"1.000"),
    ]);
    assert_eq!(
        supply.status_report().unwrap(),
        "Voltage:  4.99 ( 5.00), Current: 0.123 (1.000), CH1: Cv, Beep: On, Output: On, OCP: Off, OVP: Off"
    );
    assert_eq!(supply.channels().unwrap(), [Channel::One]);
    assert!(state.lock().unwrap().script.is_empty());
}

#[test]
fn test_flags_are_one_query() {
    let (mut supply, state) = fake_supply(&[("STATUS?", b"\x31")]);
    let flags = supply.read_flags().unwrap();
    assert_eq!(flags.beep, Switch::On);
    assert_eq!(flags.ocp, Switch::On);
    assert_eq!(flags.output, Switch::Off);
    assert_eq!(flags.channel1, Mode::Cv);
    assert_eq!(state.lock().unwrap().sent, ["STATUS?"]);
}

#[test]
fn test_measured_values_are_one_query_each() {
    let (mut supply, state) = fake_supply(&[("VOUT1?", b"12.34"), ("IOUT1?", b"0.456")]);
    assert_eq!(supply.read_measured_voltage().unwrap(), 12.34);
    assert_eq!(supply.read_measured_current().unwrap(), 0.456);
    assert_eq!(state.lock().unwrap().sent, ["VOUT1?", "IOUT1?"]);
}

#[test]
fn test_idn_is_one_trimmed_line() {
    let (mut supply, state) = fake_supply(&[("*IDN?", b"KORAD KA3005P V6.1 SN:00000000\x00\r\n")]);
    assert_eq!(supply.read_idn().unwrap(), "KORAD KA3005P V6.1 SN:00000000");
    assert_eq!(state.lock().unwrap().sent, ["*IDN?"]);
    // No answer, or one without any printable character, is an error.
    for answer in [b"".as_slice(), b"\x00\r\n", b"  "] {
        let (mut supply, _) = fake_supply(&[("*IDN?", answer)]);
        assert!(supply.read_idn().is_err());
    }
}

#[test]
fn test_save_and_load_send_the_memory_number() {
    let (mut supply, state) = fake_supply(&[("SAV1", b""), ("RCL5", b"")]);
    supply.execute(Command::Save(1)).unwrap();
    supply.execute(Command::Load(5)).unwrap();
    assert_eq!(state.lock().unwrap().sent, ["SAV1", "RCL5"]);
}

#[test]
fn test_a_memory_outside_1_to_5_is_refused_before_sending() {
    // The fake fails the test if anything is sent: its script is empty.
    for command in [
        Command::Save(0),
        Command::Save(6),
        Command::Load(0),
        Command::Load(6),
    ] {
        let (mut supply, state) = fake_supply(&[]);
        let err = supply.execute(command).unwrap_err();
        assert!(err.to_string().contains("must be 1 to 5"), "{err}");
        assert!(state.lock().unwrap().sent.is_empty());
    }
}

#[test]
fn test_no_answer_is_an_error() {
    let (mut supply, _) = fake_supply(&[("VOUT1?", b"")]);
    let err = supply.read_measured_voltage().unwrap_err();
    assert!(err.to_string().contains("did not respond"), "{err}");
}

#[test]
fn test_garbage_answer_is_an_error() {
    let (mut supply, _) = fake_supply(&[("VOUT1?", b"V?")]);
    assert!(supply.read_measured_voltage().is_err());
}

#[test]
fn test_command_without_answer_sends_its_text() {
    let (mut supply, state) = fake_supply(&[("OUT0", b"")]);
    supply.execute(Command::Power(Switch::Off)).unwrap();
    assert_eq!(state.lock().unwrap().sent, ["OUT0"]);
}

#[test]
fn test_power_supply_can_move_to_another_thread() {
    // As before the transport interface: PowerSupply is Send.
    fn assert_send<T: Send>() {}
    assert_send::<PowerSupply>();
}

//**************************************************************
// interface-file check (ifc_check)
//**************************************************************
use crate::ifc_check::declarations_only;

#[test]
fn test_ifc_check_accepts_declarations() {
    assert!(declarations_only(""));
    assert!(declarations_only(
        "pub trait T: Send {\n    fn a(&mut self, x: &str) -> Vec<u8>;\n    fn b(&self);\n}\n"
    ));
    // Types and constants are no function bodies.
    assert!(declarations_only(
        "pub struct S { pub a: u8 }\npub const N: u32 = 3;\n"
    ));
    // A function pointer type inside a declaration.
    assert!(declarations_only(
        "trait T { fn a(&self, cb: fn(u8) -> u8); }"
    ));
    // `fn` as part of a longer word is no keyword.
    assert!(declarations_only("struct Sfn { fnord: u8 }"));
}

#[test]
fn test_ifc_check_ignores_comments_and_strings() {
    assert!(declarations_only(
        "/// fn example() { body }\ntrait T { fn a(&self); }"
    ));
    assert!(declarations_only(
        "/* fn old() { } */ trait T { fn a(&self); }"
    ));
    assert!(declarations_only("const HELP: &str = \"fn x() { }\";"));
}

#[test]
fn test_ifc_check_refuses_a_function_body() {
    assert!(!declarations_only("fn free() {}"));
    assert!(!declarations_only("pub(crate) fn free(x: u8) -> u8 { x }"));
    // A default method in a trait is a body too.
    assert!(!declarations_only("trait T { fn a(&self) { } }"));
    // The first declaration is fine, the second has a body.
    assert!(!declarations_only(
        "trait T { fn a(&self); fn b(&self) -> u8 { 1 } }"
    ));
    assert!(!declarations_only("impl S { fn new() -> Self { S } }"));
}

#[test]
fn test_ifc_check_function_pointer_types_are_no_functions() {
    // A callback field: `fn(u8)` is a type, and the `{` of the next item is no body.
    assert!(declarations_only(
        "pub struct Hooks { pub cb: fn(u8) -> u8 }\ntrait T { fn a(&self); }"
    ));
    assert!(declarations_only(
        "type Cb = extern \"C\" fn (u8);\nstruct S { a: u8 }"
    ));
    // The raw identifier r#fn is a name, not the keyword.
    assert!(declarations_only(
        "struct S { r#fn: u8 }\nstruct T { a: u8 }"
    ));
    // ... and a real body after such a type is still found.
    assert!(!declarations_only(
        "struct Hooks { cb: fn(u8) }\nfn body() { }"
    ));
}

#[test]
fn test_ifc_check_character_literals_and_lifetimes() {
    // A quote or a brace as a character must not start a string or count as a body.
    assert!(declarations_only(
        "const Q: char = '\"';\nconst B: char = '{';\ntrait T { fn a(&self); }"
    ));
    assert!(declarations_only(
        "const E: char = '\\'';\nconst U: char = '\\u{7B}';"
    ));
    assert!(declarations_only(
        "const N: char = 'é';\ntrait T { fn a(&self); }"
    ));
    // A body behind a quote character is still found (it was hidden before).
    assert!(!declarations_only(
        "const Q: char = '\"';\nfn hidden() { }\nconst R: char = '\"';"
    ));
    // Lifetimes are no character literals.
    assert!(declarations_only(
        "trait T<'a> { fn a(&'a self, x: &'a str) -> &'a str; }"
    ));
    assert!(!declarations_only(
        "trait T<'a> { fn a(&'a self) -> &'a str { \"\" } }"
    ));
}

#[test]
fn test_ifc_check_raw_strings() {
    // Text inside a raw string is skipped, also with quotes inside.
    assert!(declarations_only("const A: &str = r\"fn x() { }\";"));
    assert!(declarations_only(
        "const A: &str = r#\"a \" fn x() { } \"#;\ntrait T { fn a(&self); }"
    ));
    assert!(declarations_only("const A: &[u8] = br\"fn x() { }\";"));
    assert!(declarations_only(
        "const A: &core::ffi::CStr = cr#\"a \" fn x() { } \"#;"
    ));
    // A body behind a raw string is still found.
    assert!(!declarations_only(
        "const A: &str = r#\"a \" b\"#;\nfn hidden() { }"
    ));
    // A name that merely starts with r is no raw string.
    assert!(!declarations_only("fn run() { }"));
}

#[test]
fn test_ifc_check_survives_unfinished_text() {
    // The compiler runs the check on any text: it must end, and never read past the end.
    for text in [
        "\"never closed",
        "/* never closed",
        "'",
        "'\\",
        "'\\n",
        "r#\"never closed\"",
        "r",
        "r#",
        "fn",
        "fn ",
        "f",
        "// only a comment",
        "'é",
        "b",
        "br",
        "\\",
    ] {
        let _ = declarations_only(text);
    }
    assert!(!declarations_only("fn a() {"));
    assert!(declarations_only("fn a()"));
}

#[test]
fn test_the_interface_file_passes_its_check() {
    // The compiler ran this check already (interface_mod!); here it is visible as a test.
    assert!(declarations_only(include_str!(
        "psu_data_transport/transport_ifc.rs"
    )));
}
// interface-file check END ************************************
