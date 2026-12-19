//! doc
use crate::{find_serial_port, list_serial_ports, Channel, Command, Flags, Mode, Switch};
use anyhow::Error;
use pyo3::create_exception;
use pyo3::exceptions::PyException;
use pyo3::prelude::*;
use pyo3::PyErr;

//**************************************************************
// PsuError
//**************************************************************
create_exception!(
    psuctl,
    PsuError,
    PyException,
    "An error of the power supply or of its port: no supply found, a port that cannot be \
     opened, an answer that cannot be read, a value that is refused. It derives from \
     Exception, so `except Exception` still catches it."
);
// PsuError END *************************************************

struct SupplyError(Error);

impl From<SupplyError> for PyErr {
    fn from(error: SupplyError) -> Self {
        PsuError::new_err(error.0.to_string())
    }
}

impl From<Error> for SupplyError {
    fn from(error: Error) -> Self {
        Self(error)
    }
}

//**************************************************************
// Mode
//**************************************************************
/// How the supply regulates its output right now.
// A type of its own, not the library's `Mode`: the library stays free of pyo3
// attributes, and Python gets the names it expects (Mode.CC, Mode.CV).
// eq and hash, no eq_int: a Mode equals only a Mode (never a number) and can be a
// dictionary key or a member of a set.
#[pyclass(
    eq,
    hash,
    frozen,
    skip_from_py_object,
    name = "Mode",
    module = "psuctl"
)]
#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
enum PyMode {
    /// Constant current: the load draws the current limit, the voltage is below its setpoint.
    #[pyo3(name = "CC")]
    Cc,
    /// Constant voltage: the output is at the voltage setpoint.
    #[pyo3(name = "CV")]
    Cv,
    /// The output is off: the supply regulates nothing.
    #[pyo3(name = "OUTPUT_OFF")]
    OutputOff,
}

impl From<Option<Mode>> for PyMode {
    fn from(mode: Option<Mode>) -> Self {
        match mode {
            Some(Mode::Cc) => PyMode::Cc,
            Some(Mode::Cv) => PyMode::Cv,
            None => PyMode::OutputOff,
        }
    }
}
// Mode END *****************************************************

// unsendable: the serial port handle (Box<dyn SerialPort>) is not Sync, which
// pyo3 >= 0.23 requires for a plain #[pyclass]. With unsendable, a PowerSupply
// may only be used from the Python thread that created it; using it from another
// thread raises pyo3_runtime.PanicException (a BaseException, not an Exception)
// instead of racing on the port.
#[pyclass(unsendable)]
/// Represents a power supply device.
struct PowerSupply {
    inner: crate::PowerSupply,
}

// helper methods
impl PowerSupply {
    /// Execute a command on the power supply.
    ///
    /// Args:
    ///     command: Command to be executed.
    ///
    /// Returns:
    ///     Result of executing the command.
    fn _execute(&mut self, command: Command) -> PyResult<()> {
        Ok(self
            .inner
            .execute(command)
            .map_err(Into::<SupplyError>::into)?)
    }

    /// Get the flags of the power supply (one query instead of the five of the status).
    fn _flags(&mut self) -> PyResult<Flags> {
        Ok(self.inner.read_flags().map_err(Into::<SupplyError>::into)?)
    }
}

#[pymethods]
impl PowerSupply {
    #[new]
    /// Initialize a new PowerSupply instance.
    ///
    /// Args:
    ///     serial_port: Optional serial port for communication.
    ///
    /// Returns:
    ///     New instance of PowerSupply.
    // The signature makes the parameter optional in Python: without it pyo3 requires
    // the argument, and PowerSupply() raises a TypeError.
    #[pyo3(signature = (serial_port=None))]
    fn new(serial_port: Option<&str>) -> PyResult<Self> {
        let supply = match serial_port {
            Some(port) => PowerSupply {
                inner: crate::PowerSupply::new(port).map_err(Into::<SupplyError>::into)?,
            },
            None => PowerSupply {
                inner: find_serial_port().map_err(Into::<SupplyError>::into)?,
            },
        };
        Ok(supply)
    }

    /// List all available and compatible power supplies.
    ///
    /// Returns:
    ///     A list of strings representing serial ports controlling power supplies.
    #[staticmethod]
    fn list_power_supplies() -> PyResult<Vec<String>> {
        Ok(list_serial_ports()
            .into_iter()
            .map(|p| p.port_name)
            .collect())
    }

    /// Execute a raw command on the power supply.
    ///
    /// Args:
    ///     command: Raw command string.
    ///
    /// Returns:
    ///     Response from executing the command.
    fn execute(&mut self, command: &str) -> PyResult<Vec<u8>> {
        Ok(self
            .inner
            .run_command(command)
            .map_err(Into::<SupplyError>::into)?)
    }

    /// Get the measured output current of the power supply, in amperes (not the setpoint).
    #[getter]
    fn get_current(&mut self) -> PyResult<f32> {
        Ok(self
            .inner
            .read_measured_current()
            .map_err(Into::<SupplyError>::into)?)
    }

    /// Set the output current of the power supply.
    /// Args:
    ///     i: ampere's to be set.
    #[setter]
    fn set_current(&mut self, i: f32) -> PyResult<()> {
        let command = Command::Current(i);
        self._execute(command)
    }

    /// Get the measured output voltage of the power supply, in volts (not the setpoint).
    #[getter]
    fn get_voltage(&mut self) -> PyResult<f32> {
        Ok(self
            .inner
            .read_measured_voltage()
            .map_err(Into::<SupplyError>::into)?)
    }

    /// Set the output voltage of the power supply.
    ///
    /// Args:
    ///     v: volt's to be set.
    #[setter]
    fn set_voltage(&mut self, v: f32) -> PyResult<()> {
        let command = Command::Voltage(v);
        self._execute(command)
    }

    /// Get the measured output voltage of the power supply, in volts (the same as `voltage`).
    #[getter]
    fn get_measured_voltage(&mut self) -> PyResult<f32> {
        self.get_voltage()
    }

    /// Get the measured output current of the power supply, in amperes (the same as `current`).
    #[getter]
    fn get_measured_current(&mut self) -> PyResult<f32> {
        self.get_current()
    }

    /// What the power supply says it is: maker, model, firmware version and serial number in
    /// one line. It holds the serial number: keep it out of public logs.
    #[getter]
    fn get_idn(&mut self) -> PyResult<String> {
        Ok(self.inner.read_idn().map_err(Into::<SupplyError>::into)?)
    }

    /// Get the status information of the power supply as text: one line per channel.
    #[getter]
    fn get_status(&mut self) -> PyResult<String> {
        Ok(self
            .inner
            .status_report()
            .map_err(Into::<SupplyError>::into)?)
    }

    /// Enable the output of the the power supply.
    fn enable(&mut self) -> PyResult<()> {
        let command = Command::Power(Switch::On);
        self._execute(command)
    }

    /// Disable the output of the the power supply.
    fn disable(&mut self) -> PyResult<()> {
        let command = Command::Power(Switch::Off);
        self._execute(command)
    }

    /// Get the power supply's off/on state.
    fn is_off(&mut self) -> PyResult<bool> {
        Ok(!Into::<bool>::into(self._flags()?.output))
    }

    /// Get the power supply's on/off state.
    fn is_on(&mut self) -> PyResult<bool> {
        Ok(self._flags()?.output.into())
    }

    /// Is beeping enabled.
    ///
    /// Returns:
    ///     `True` if beeping is enabled, otherwise `False`.
    #[getter]
    fn get_beep(&mut self) -> PyResult<bool> {
        Ok(self._flags()?.beep.into())
    }

    /// Set the beep state of the power supply.
    #[setter]
    fn set_beep(&mut self, enable: bool) -> PyResult<()> {
        let command = Command::Beep(Switch::from(enable));
        self._execute(command)
    }

    /// The regulation mode of the output: `Mode.CV` (constant voltage), `Mode.CC`
    /// (constant current, the load is at the current limit) or `Mode.OUTPUT_OFF`.
    #[getter]
    fn get_mode(&mut self) -> PyResult<PyMode> {
        Ok(self._flags()?.mode(Channel::One).into())
    }

    /// Save the current settings/configuration of the power supply.
    ///
    /// Args:
    ///     id: Memory slot to save to (M: 1-5).
    fn save(&mut self, id: u32) -> PyResult<()> {
        let command = Command::Save(id);
        self._execute(command)
    }

    /// Load stored settings/configuration to the power supply.
    ///
    /// Args:
    ///     id: Memory slot to load from (M: 1-5).
    fn load(&mut self, id: u32) -> PyResult<()> {
        let command = Command::Load(id);
        self._execute(command)
    }

    /// Is the over current protection enabled.
    ///
    /// Returns:
    ///     `True` if ocp is enabled, otherwise `False`.
    #[getter]
    fn get_ocp(&mut self) -> PyResult<bool> {
        Ok(self._flags()?.ocp.into())
    }

    /// Is the over voltage protection enabled.
    ///
    /// Returns:
    ///     `True` if ovp is enabled, otherwise `False`.
    #[getter]
    fn get_ovp(&mut self) -> PyResult<bool> {
        Ok(self._flags()?.ovp.into())
    }

    /// Set the over current protection state of the power supply.
    ///
    /// Args:
    ///     enable: ocp if `True`, otherwise disable ocp.
    #[setter]
    fn set_ocp(&mut self, enable: bool) -> PyResult<()> {
        let command = Command::Ocp(Switch::from(enable));
        self._execute(command)
    }

    /// Set the over voltage protection state of the power supply.
    ///
    /// Args:
    ///     enable: ovp if `True`, otherwise disable ovp.
    #[setter]
    fn set_ovp(&mut self, enable: bool) -> PyResult<()> {
        let command = Command::Ovp(Switch::from(enable));
        self._execute(command)
    }
}

/// Python module for interfacing with the PowerSupply class. The function name
/// is the module name (`psuctl.psuctl`, see pyproject.toml).
#[pymodule]
fn psuctl(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PowerSupply>()?;
    m.add_class::<PyMode>()?;
    m.add("PsuError", m.py().get_type::<PsuError>())?;
    Ok(())
}
