// Uses every public item of psuctl, so a removed or changed item fails the
// build. Runs without a power supply: what needs a real one is only type-checked;
// the commands themselves run on a data transport of our own (demo_fake_impl.rs),
// which also proves that a user can add a transport without changing psuctl.
use psuctl::{
    Channel, ChannelStatus, Command, Flags, IPsuDataTransport, Mode, PowerSupply, Status, Switch,
};

mod demo_fake_impl;
use demo_fake_impl::DemoFakeTransport;

//**************************************************************
// type_checked_only
//**************************************************************
/// Never called: compiles the calls that need a real supply.
#[allow(dead_code)]
fn type_checked_only(mut psu: PowerSupply) -> anyhow::Result<()> {
    psu.execute(Command::Power(Switch::Off))?;
    psu.execute(Command::Beep(Switch::On))?;
    psu.execute(Command::Ovp(Switch::On))?;
    psu.execute(Command::Ocp(Switch::On))?;
    psu.execute(Command::Save(1))?;
    psu.execute(Command::Load(1))?;
    psu.execute(Command::Voltage(5.0))?;
    psu.execute(Command::Current(0.5))?;
    let status: Status = psu.status()?;
    let _: f32 = status.voltage + status.current + status.set_voltage + status.set_current;
    let flags: &Flags = &status.flags;
    let _: (&Mode, &Mode, &Switch, &Switch) =
        (&flags.channel1, &flags.channel2, &flags.beep, &flags.output);
    // Deprecated since 0.8.2, still part of the interface.
    #[allow(deprecated)]
    let _: &psuctl::Lock = &flags.lock;
    let _: (&Switch, &Switch) = (&flags.ocp, &flags.ovp);
    let _: (Option<Mode>, Option<Mode>) = (flags.mode(Channel::One), flags.mode(Channel::Two));
    let _: &[Channel] = psu.channels()?;
    let one: ChannelStatus = psu.read_channel_status(Channel::One)?;
    let _: (Channel, f32, Option<Mode>) = (
        one.channel,
        one.voltage + one.current + one.set_voltage + one.set_current,
        one.mode,
    );
    println!("{one}");
    let report: String = psu.status_report()?;
    println!("{report}");
    println!("{status}");
    let _: bool = psu.read_output_enable()?;
    let _: Flags = psu.read_flags()?;
    let _: String = psu.read_idn()?;
    let _: f32 = psu.read_set_voltage()? + psu.read_set_current()?;
    let _: f32 = psu.read_measured_voltage()? + psu.read_measured_current()?;
    let _: fn(Box<dyn psuctl::serialport::SerialPort>) -> anyhow::Result<PowerSupply> =
        PowerSupply::new_from_serial;
    #[allow(deprecated)]
    let _ = (psuctl::Lock::Locked, psuctl::Lock::Unlocked);
    let _ = (Channel::One, Channel::Two, Mode::Cc, Mode::Cv);
    let _: Option<psuctl::cli::Psuctl> = None;
    Ok(())
}
// type_checked_only END ****************************************


//**************************************************************
// old_name_still_compiles
//**************************************************************
/// Code written for 0.7 names the supply `Ka3005p`: it still compiles (with a
/// deprecation warning, allowed here) and is the same type as `PowerSupply`.
#[allow(dead_code, deprecated)]
fn old_name_still_compiles(psu: psuctl::Ka3005p) -> PowerSupply {
    psu
}
// old_name_still_compiles END **********************************


//**************************************************************
// own_transport_works
//**************************************************************
/// A `PowerSupply` on our own implementation of `IPsuDataTransport`: every kind of call
/// goes through it and comes back parsed.
fn own_transport_works() -> anyhow::Result<()> {
    let _: fn(Box<dyn IPsuDataTransport>) -> PowerSupply = PowerSupply::new_from_transport;
    let mut psu = PowerSupply::new_from_transport(Box::new(DemoFakeTransport::default()));
    psu.execute(Command::Voltage(12.5))?;
    psu.execute(Command::Current(0.25))?;
    assert_eq!(psu.read_set_voltage()?, 12.5);
    assert_eq!(psu.read_set_current()?, 0.25);
    assert_eq!(psu.read_measured_voltage()?, 12.5);
    assert!(!psu.read_output_enable()?);
    psu.execute(Command::Power(Switch::On))?;
    let status = psu.status()?;
    assert_eq!(status.flags.output, Switch::On);
    assert_eq!(status.flags.channel1, Mode::Cv);
    assert_eq!(status.set_voltage, 12.5);
    assert_eq!(status.current, 0.25);
    assert_eq!(psu.read_flags()?.output, Switch::On);
    assert_eq!(psu.read_idn()?, "DEMO FAKE V0.0 SN:00000000");
    // A memory outside 1 to 5 is refused by the library, before anything is transmitted.
    assert!(psu.execute(Command::Save(6)).is_err());
    assert!(psu.execute(Command::Load(0)).is_err());
    psu.execute(Command::Save(5))?;
    println!("own transport: {status}");
    Ok(())
}
// own_transport_works END **************************************


//**************************************************************
// main
//**************************************************************
fn main() -> anyhow::Result<()> {
    // Switch conversions and parsing
    assert!(bool::from(Switch::On));
    assert_eq!(Switch::from(false), Switch::Off);
    assert_eq!("on".parse::<Switch>().ok(), Some(Switch::On));
    assert_eq!(String::from(Command::Voltage(5.0)), "VSET1:5.00");

    // Without hardware: listing works, opening a missing port is an error
    let ports = psuctl::list_serial_ports();
    println!("detected supplies: {}", ports.len());
    assert!(PowerSupply::new("NO-SUCH-PORT").is_err());
    if ports.is_empty() {
        assert!(psuctl::find_serial_port().is_err());
    }

    // Commands on a data transport that is not part of psuctl
    own_transport_works()?;
    println!("API test passed");
    Ok(())
}
// main END *****************************************************
