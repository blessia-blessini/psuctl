// Uses every public item of upstream ka3005p 0.7.0, so a removed or changed
// item fails the build. Runs without a power supply: what needs one is only
// type-checked.
use ka3005p::{Channel, Command, Flags, Ka3005p, Lock, Mode, Status, Switch};

//**************************************************************
// type_checked_only
//**************************************************************
/// Never called: compiles the calls that need a real supply.
#[allow(dead_code)]
fn type_checked_only(mut psu: Ka3005p) -> anyhow::Result<()> {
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
    let _: (&Mode, &Mode, &Switch, &Lock, &Switch) =
        (&flags.channel1, &flags.channel2, &flags.beep, &flags.lock, &flags.output);
    println!("{status}");
    let _: bool = psu.read_output_enable()?;
    let _: f32 = psu.read_set_voltage()? + psu.read_set_current()?;
    let _: f32 = psu.read_measured_voltage()? + psu.read_measured_current()?;
    let _: fn(Box<dyn ka3005p::serialport::SerialPort>) -> anyhow::Result<Ka3005p> =
        Ka3005p::new_from_serial;
    let _ = (Channel::One, Channel::Two, Lock::Locked, Lock::Unlocked, Mode::Cc, Mode::Cv);
    let _: Option<ka3005p::cli::Ka3005p> = None;
    Ok(())
}
// type_checked_only END ****************************************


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
    let ports = ka3005p::list_serial_ports();
    println!("detected supplies: {}", ports.len());
    assert!(Ka3005p::new("NO-SUCH-PORT").is_err());
    if ports.is_empty() {
        assert!(ka3005p::find_serial_port().is_err());
    }
    println!("drop-in test passed");
    Ok(())
}
// main END *****************************************************
