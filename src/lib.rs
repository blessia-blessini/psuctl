//! This library helps connect to common power lab bench supplies from Tenma, Farnell, Stamos, Korad, Velleman, RS and various other clones.

//! A quick example of using the library:
//! ```no_run
//! use psuctl::{PowerSupply, Command, Switch};
//!
//! // There is a helper function to automatically find the power supply
//! let mut dev = psuctl::find_serial_port().unwrap();
//! // or if you wish to target a particular serial port
//! let mut dev = PowerSupply::new("/dev/ttyACM0").unwrap();
//!
//! println!("{}", dev.status().unwrap());
//! // "Voltage: 12.00 (12.00), Current: 0.305 (1.000), CH1: Cv, Beep: On, Output: On, OCP: Off, OVP: Off"
//!
//! // Switching the power supply off
//! dev.execute(Command::Power(Switch::Off)).unwrap();
//! // Setting the voltage to 12.1v
//! dev.execute(Command::Voltage(12.1)).unwrap();
//! ```

//! You can also use the accompanying command line utility `psuctl`:
//! ```text
//! > psuctl status
//! Voltage: 12.00 (12.00), Current: 0.305 (1.000), CH1: Cv, Beep: On, Output: On, OCP: Off, OVP: Off
//! > psuctl power off
//! > psuctl voltage 12.1
//! ```

#![deny(warnings)]
#![warn(missing_docs)]
use std::fmt;
use std::str;

#[doc(hidden)] // Users of the library shouldn't use this
pub mod cli;
pub use serialport;
mod ifc_check;
mod psu_data_transport;
#[cfg(feature = "python_module")]
pub mod py_module;
pub use psu_data_transport::IPsuDataTransport;

/// On / Off
#[derive(Debug, PartialEq, Eq, Copy, Clone)]
pub enum Switch {
    /// Enable the feature/output
    On,
    /// Disable the feature/output
    Off,
}

impl From<Switch> for bool {
    fn from(w: Switch) -> bool {
        match w {
            Switch::On => true,
            Switch::Off => false,
        }
    }
}

impl std::convert::From<bool> for Switch {
    fn from(x: bool) -> Self {
        if x {
            Switch::On
        } else {
            Switch::Off
        }
    }
}

/// The numbers of the memories that [`Command::Save`] and [`Command::Load`] accept.
const MEMORY_IDS: std::ops::RangeInclusive<u32> = 1..=5;

/// Commands supported by the power supply.
#[derive(Debug)]
pub enum Command {
    /// Enable/Disable Power
    Power(Switch),
    /// Enable/Disable Beep
    Beep(Switch),
    /// Enable/Disable over voltage protection
    Ovp(Switch),
    /// Enable/Disable over current protection
    Ocp(Switch),
    /// Store current settings to memory. Supports 1 to 5
    Save(u32),
    /// Load stored setting. Note will disable power supply output on load.
    Load(u32),
    /// Sets the voltage. Units in Volts
    Voltage(f32),
    /// Sets the current. Units in Amps
    Current(f32),
}

/// Structure containing all the information fields from the power supply
#[allow(deprecated)] // the field `lock` and its type `Lock` are deprecated together
#[derive(Debug, PartialEq, Eq)]
pub struct Flags {
    /// The raw byte
    flags: u8,
    /// Channel 1. CV or CC mode
    pub channel1: Mode,
    /// Channel 2. CV or CC mode
    pub channel2: Mode,
    /// Interface beep enabled or disabled.
    pub beep: Switch,
    /// Bit 5 read as "interface locked", as the protocol description of the maker names it.
    /// On a KA3005P with firmware V6.1 this bit follows the over current protection instead
    /// (see [`Flags::ocp`]), so there `Locked` means "over current protection on"; locking
    /// the panel with its LOCK key changes no bit of the flags on that supply.
    #[deprecated(
        since = "0.8.2",
        note = "on the measured KA3005P this bit is the over current protection: use `ocp`"
    )]
    pub lock: Lock,
    /// Output enabled / disabled
    pub output: Switch,
    /// Over current protection enabled / disabled (bit 5; seen on a KA3005P, firmware V6.1:
    /// the bit follows `OCP1` / `OCP0`).
    pub ocp: Switch,
    /// Over voltage protection enabled / disabled (bit 7; seen on a KA3005P, firmware V6.1:
    /// the bit follows `OVP1` / `OVP0`).
    pub ovp: Switch,
}

/// Channel One / Two
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Channel {
    /// Channel One of the power supply
    One,
    /// Channel Two of the power supply (if your device has one)
    Two,
}

/// Locked / Unlocked
#[deprecated(
    since = "0.8.2",
    note = "the status bit it was read from is the over current protection on the measured KA3005P: use `Flags::ocp`"
)]
#[derive(Debug, PartialEq, Eq)]
pub enum Lock {
    /// Device is currently locked. Ignores physical buttons but will still respond to serial commands
    Locked,
    /// Device is currently unlocked.
    Unlocked,
}

/// CC or CV mode
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Mode {
    /// Power supply is in Constant Current mode
    Cc,
    /// Power supply is in Constant Voltage mode
    Cv,
}

/// Contains the current Voltage, Current and Flags of the power supply
pub struct Status {
    /// Flags as reported by the power supply
    pub flags: Flags,
    /// Voltage in volts
    pub voltage: f32,
    /// Current in amps
    pub current: f32,
    /// Target Voltage in volts
    pub set_voltage: f32,
    /// Current Limit in amps
    pub set_current: f32,
}

/// The measured values, the setpoints and the regulation mode of one channel.
#[derive(Debug, PartialEq)]
#[non_exhaustive]
pub struct ChannelStatus {
    /// Which channel
    pub channel: Channel,
    /// Voltage in volts
    pub voltage: f32,
    /// Current in amps
    pub current: f32,
    /// Target Voltage in volts
    pub set_voltage: f32,
    /// Current Limit in amps
    pub set_current: f32,
    /// CC or CV; `None` while the output is off
    pub mode: Option<Mode>,
}

impl Channel {
    /// The number of the channel as the protocol writes it: 1 or 2.
    fn number(self) -> u8 {
        match self {
            Channel::One => 1,
            Channel::Two => 2,
        }
    }
}

/// The model names (as part of the answer to `*IDN?`) of supplies with two channels. Every
/// other supply is taken to have one. Not tested on a real two-channel supply.
const TWO_CHANNEL_MODELS: [&str; 1] = ["KA3305P"];

//**************************************************************
// channels_of_model
//**************************************************************
/// The channels of the supply that answered `*IDN?` with `idn`.
fn channels_of_model(idn: &str) -> &'static [Channel] {
    if TWO_CHANNEL_MODELS.iter().any(|model| idn.contains(model)) {
        &[Channel::One, Channel::Two]
    } else {
        &[Channel::One]
    }
}
// channels_of_model END ****************************************

//**************************************************************
// write_channel_line
//**************************************************************
/// The part of a status line that belongs to one channel, e.g.
/// `Voltage:  5.00 ( 5.00), Current: 0.100 (0.500), CH1: Cv`. The mode is `OutputOFF`
/// while the output is off: the supply regulates nothing then.
fn write_channel_line(
    f: &mut fmt::Formatter<'_>,
    channel: Channel,
    values: [f32; 4],
    mode: Option<Mode>,
) -> fmt::Result {
    // The order of `read_channel_values`.
    let [voltage, current, set_voltage, set_current] = values;
    write!(
        f,
        "Voltage: {voltage:5.2} ({set_voltage:5.2}), Current: {current:5.3} ({set_current:5.3}), CH{}: ",
        channel.number()
    )?;
    match mode {
        Some(mode) => write!(f, "{mode:?}"),
        None => write!(f, "OutputOFF"),
    }
}
// write_channel_line END ***************************************

impl fmt::Display for ChannelStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_channel_line(
            f,
            self.channel,
            [
                self.voltage,
                self.current,
                self.set_voltage,
                self.set_current,
            ],
            self.mode,
        )
    }
}

impl std::str::FromStr for Switch {
    type Err = anyhow::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_ref() {
            "on" => Ok(Switch::On),
            "off" => Ok(Switch::Off),
            _ => Err(anyhow::anyhow!("Value must be either 'on' or 'off'")),
        }
    }
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Channel 1, then the flags of the whole supply.
        write_channel_line(
            f,
            Channel::One,
            [
                self.voltage,
                self.current,
                self.set_voltage,
                self.set_current,
            ],
            self.flags.mode(Channel::One),
        )?;
        write!(
            f,
            ", Beep: {:?}, Output: {:?}, OCP: {:?}, OVP: {:?}",
            self.flags.beep, self.flags.output, self.flags.ocp, self.flags.ovp,
        )
    }
}

impl From<u8> for Flags {
    fn from(flags: u8) -> Self {
        Flags::new(flags)
    }
}
impl Flags {
    /// The regulation mode of `channel`: CC or CV, or `None` while the output is off (the
    /// supply regulates nothing then, and reports the bit of the mode as 0).
    pub fn mode(&self, channel: Channel) -> Option<Mode> {
        if self.output == Switch::Off {
            return None;
        }
        let bit = match channel {
            Channel::One => 0x01,
            Channel::Two => 0x02,
        };
        Some(if self.flags & bit != 0 {
            Mode::Cv
        } else {
            Mode::Cc
        })
    }

    #[allow(deprecated)] // fills the deprecated field `lock`
    fn new(flags: u8) -> Self {
        let channel1 = if flags & 0x01 != 0 {
            Mode::Cv
        } else {
            Mode::Cc
        };
        let channel2 = if flags & 0x02 != 0 {
            Mode::Cv
        } else {
            Mode::Cc
        };
        let beep = if flags & 0x10 != 0 {
            Switch::On
        } else {
            Switch::Off
        };
        let lock = if flags & 0x20 != 0 {
            Lock::Locked
        } else {
            Lock::Unlocked
        };
        let output = if flags & 0x40 != 0 {
            Switch::On
        } else {
            Switch::Off
        };
        Flags {
            flags,
            channel1,
            channel2,
            beep,
            lock,
            output,
            ocp: Switch::from(flags & 0x20 != 0),
            ovp: Switch::from(flags & 0x80 != 0),
        }
    }
}

/// A helper function to list all of the detected power supplies.
pub fn list_serial_ports() -> Vec<serialport::SerialPortInfo> {
    let serial_devices: Vec<serialport::SerialPortInfo> = serialport::available_ports()
        .unwrap()
        .into_iter()
        .filter(|info| match &info.port_type {
            serialport::SerialPortType::UsbPort(usb) => usb.vid == 1046,
            _ => false,
        })
        .collect();
    serial_devices
}

/// Helper function that automatically finds and connects to a power supply.
pub fn find_serial_port() -> anyhow::Result<PowerSupply> {
    let serial_devices = list_serial_ports();

    match serial_devices.len() {
        0 => Err(anyhow::anyhow!("No Power Supply Found!")),
        _ => PowerSupply::new(&serial_devices[0].port_name),
    }
}

impl std::convert::From<Command> for String {
    fn from(c: Command) -> Self {
        match c {
            Command::Power(s) => match s {
                Switch::On => String::from("OUT1"),
                Switch::Off => String::from("OUT0"),
            },
            Command::Ovp(s) => match s {
                Switch::On => String::from("OVP1"),
                Switch::Off => String::from("OVP0"),
            },
            Command::Ocp(s) => match s {
                Switch::On => String::from("OCP1"),
                Switch::Off => String::from("OCP0"),
            },
            Command::Beep(s) => match s {
                Switch::On => String::from("BEEP1"),
                Switch::Off => String::from("BEEP0"),
            },
            Command::Save(id) => format!("SAV{}", id),
            Command::Load(id) => format!("RCL{}", id),
            Command::Voltage(v) => format!("VSET1:{:.2}", v),
            Command::Current(i) => format!("ISET1:{:.3}", i),
        }
    }
}

/// The power supply. The main object of the library.
pub struct PowerSupply {
    transport: Box<dyn IPsuDataTransport>,
    /// The channels of the supply, known after the first [`PowerSupply::channels`].
    channels: Option<&'static [Channel]>,
}

/// The name of [`PowerSupply`] up to 0.7 (crate `ka3005p` and psuctl 0.7.x).
#[deprecated(since = "0.8.0", note = "renamed to `PowerSupply`")]
pub type Ka3005p = PowerSupply;

impl PowerSupply {
    /// Create a power supply object from a serial port address.
    pub fn new(port_name: &str) -> anyhow::Result<Self> {
        Ok(Self::new_from_transport(
            psu_data_transport::open_serial_ka3005p(port_name)?,
        ))
    }

    /// A convenience function to use if your power supply happens to be picky with the settings.
    /// Note the library defaults have fairly large margins so this should be unnecessary.
    pub fn new_from_serial(serial: Box<dyn serialport::SerialPort>) -> anyhow::Result<Self> {
        Ok(Self::new_from_transport(
            psu_data_transport::serial_ka3005p_from_serial(serial),
        ))
    }

    /// Create a power supply object on your own data transport: anything that implements
    /// [`IPsuDataTransport`] - a network bridge, another kind of port, a simulated supply for
    /// tests or demos. The supply must understand the KA3005P commands.
    ///
    /// ```
    /// use psuctl::{Command, IPsuDataTransport, PowerSupply};
    ///
    /// /// A simulated supply that remembers the voltage it was set to.
    /// struct DemoFake {
    ///     voltage: f32,
    /// }
    ///
    /// impl IPsuDataTransport for DemoFake {
    ///     fn exchange(&mut self, command: &str) -> anyhow::Result<Vec<u8>> {
    ///         if let Some(value) = command.strip_prefix("VSET1:") {
    ///             self.voltage = value.parse()?;
    ///             return Ok(Vec::new()); // a command: no answer
    ///         }
    ///         match command {
    ///             "VSET1?" => Ok(format!("{:05.2}", self.voltage).into_bytes()),
    ///             _ => Ok(Vec::new()),
    ///         }
    ///     }
    /// }
    ///
    /// let mut psu = PowerSupply::new_from_transport(Box::new(DemoFake { voltage: 0.0 }));
    /// psu.execute(Command::Voltage(12.5)).unwrap();
    /// assert_eq!(psu.read_set_voltage().unwrap(), 12.5);
    /// ```
    pub fn new_from_transport(transport: Box<dyn IPsuDataTransport>) -> Self {
        PowerSupply {
            transport,
            channels: None,
        }
    }

    /// Execute a command on the power supply.
    /// Note that these supplies do not return anything on a command so the result only indicates if the serial transfer was successful.
    /// You will need to check that status to make sure the power supply is now in the state you expect.
    pub fn execute(&mut self, command: Command) -> anyhow::Result<()> {
        if let Command::Save(id) | Command::Load(id) = command {
            anyhow::ensure!(
                MEMORY_IDS.contains(&id),
                "The memory must be {} to {}, not {id}",
                MEMORY_IDS.start(),
                MEMORY_IDS.end()
            );
        }
        self.run_command(&String::from(command))?;
        Ok(())
    }

    /// Read what the power supply says it is: maker, model, firmware version and serial number
    /// in one line, e.g. `KORAD KA3005P V6.1 SN:12345678`. As it holds the serial number, do not
    /// put it into public logs or screenshots.
    pub fn read_idn(&mut self) -> anyhow::Result<String> {
        let idn = Self::printable_ascii(self.run_command_response("*IDN?")?);
        let idn = idn.trim();
        anyhow::ensure!(!idn.is_empty(), "PSU did not respond with data");
        Ok(idn.to_string())
    }

    /// The channels of the supply, from its model name: asks `*IDN?` once and remembers the
    /// result. A supply whose model is not known as a two-channel one, or that gives no
    /// answer to `*IDN?`, has one channel. An error of the data transport is returned and
    /// nothing is remembered, so the next call asks again.
    pub fn channels(&mut self) -> anyhow::Result<&'static [Channel]> {
        if let Some(channels) = self.channels {
            return Ok(channels);
        }
        // No answer gives an empty text: no model name, so one channel.
        let idn = Self::printable_ascii(self.run_command("*IDN?")?);
        let channels = channels_of_model(&idn);
        self.channels = Some(channels);
        Ok(channels)
    }

    /// Retrieve status information from the power supply
    /// Returns a struct containing all the information about the power supply
    /// (the values are those of channel 1).
    pub fn status(&mut self) -> anyhow::Result<Status> {
        let flags = self.read_flags()?;
        let [voltage, current, set_voltage, set_current] =
            self.read_channel_values(Channel::One)?;
        Ok(Status {
            flags,
            voltage,
            current,
            set_voltage,
            set_current,
        })
    }

    /// Read the measured values, the setpoints and the mode of one channel (five queries).
    pub fn read_channel_status(&mut self, channel: Channel) -> anyhow::Result<ChannelStatus> {
        let flags = self.read_flags()?;
        self.channel_status_with(&flags, channel)
    }

    /// The status of the whole supply as text: one line per channel. The first line is the
    /// [`Status`] (channel 1 and the flags of the supply); a supply with a second channel
    /// gets a second line with that channel's values and mode. The channels come from
    /// [`channels`](Self::channels), which asks `*IDN?` on its first call.
    pub fn status_report(&mut self) -> anyhow::Result<String> {
        let channels = self.channels()?;
        let status = self.status()?;
        let mut report = status.to_string();
        for &channel in channels.iter().filter(|&&c| c != Channel::One) {
            let line = self.channel_status_with(&status.flags, channel)?;
            report.push('\n');
            report.push_str(&line.to_string());
        }
        Ok(report)
    }

    /// The four values of `channel` and its mode out of flags that were already read.
    fn channel_status_with(
        &mut self,
        flags: &Flags,
        channel: Channel,
    ) -> anyhow::Result<ChannelStatus> {
        let [voltage, current, set_voltage, set_current] = self.read_channel_values(channel)?;
        Ok(ChannelStatus {
            channel,
            voltage,
            current,
            set_voltage,
            set_current,
            mode: flags.mode(channel),
        })
    }

    /// Measured voltage, measured current, voltage setpoint, current limit of `channel`.
    fn read_channel_values(&mut self, channel: Channel) -> anyhow::Result<[f32; 4]> {
        let n = channel.number();
        let mut values = [0.0; 4];
        for (value, query) in values.iter_mut().zip(["VOUT", "IOUT", "VSET", "ISET"]) {
            *value = Self::printable_ascii(self.run_command_response(&format!("{query}{n}?"))?)
                .parse()?;
        }
        Ok(values)
    }

    /// Read the flags (mode, beep, output, ocp, ovp) from the power supply: one query, where
    /// [`status`](Self::status) needs five.
    pub fn read_flags(&mut self) -> anyhow::Result<Flags> {
        Ok(self.run_command_response("STATUS?")?[0].into())
    }

    /// Read the output enable status from the power supply (one query)
    pub fn read_output_enable(&mut self) -> anyhow::Result<bool> {
        Ok(self.read_flags()?.output.into())
    }

    /// Read the set voltage from the power supply
    pub fn read_set_voltage(&mut self) -> anyhow::Result<f32> {
        let set_voltage = Self::printable_ascii(self.run_command_response("VSET1?")?).parse()?;
        Ok(set_voltage)
    }

    /// Read the set current from the power supply
    pub fn read_set_current(&mut self) -> anyhow::Result<f32> {
        let set_current = Self::printable_ascii(self.run_command_response("ISET1?")?).parse()?;
        Ok(set_current)
    }

    /// Read the measured voltage from the power supply
    pub fn read_measured_voltage(&mut self) -> anyhow::Result<f32> {
        let voltage = Self::printable_ascii(self.run_command_response("VOUT1?")?).parse()?;
        Ok(voltage)
    }

    /// Read the measured current from the power supply
    pub fn read_measured_current(&mut self) -> anyhow::Result<f32> {
        let current = Self::printable_ascii(self.run_command_response("IOUT1?")?).parse()?;
        Ok(current)
    }

    /// Helper function to extract printable ASCII characters from byte vector
    fn printable_ascii(bytes: Vec<u8>) -> String {
        bytes
            .into_iter()
            .filter(|&b| (32..=126).contains(&b))
            .collect::<Vec<u8>>()
            .into_iter()
            .map(|b| b as char)
            .collect()
    }

    fn run_command_response(&mut self, command: &str) -> anyhow::Result<Vec<u8>> {
        let res = self.run_command(command)?;
        anyhow::ensure!(!res.is_empty(), "PSU did not respond with data");
        Ok(res)
    }

    fn run_command(&mut self, command: &str) -> anyhow::Result<Vec<u8>> {
        self.transport.exchange(command)
    }
}

#[cfg(test)]
mod tests;
