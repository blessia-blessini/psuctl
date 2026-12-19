# Type information for editors and type checkers. The class itself is in the
# native module psuctl.psuctl (built from src/py_module.rs); scripts/smoke_test.py
# checks that this file names exactly the public members of each class.
from typing import ClassVar, List, Optional

__all__ = ["Mode", "PowerSupply", "PsuError"]

class PsuError(Exception):
    """An error of the power supply or of its port: no supply found, a port that cannot be opened,
    an answer that cannot be read, a value that is refused."""

class Mode:
    """How the supply regulates its output: compare with `==`, e.g. `power_supply.mode == Mode.CC`."""

    CC: ClassVar["Mode"]
    """Constant current: the load is at the current limit."""
    CV: ClassVar["Mode"]
    """Constant voltage: the output is at the voltage setpoint."""
    OUTPUT_OFF: ClassVar["Mode"]
    """The output is off: the supply regulates nothing."""

class PowerSupply:
    """A Korad KA3005P or compatible power supply on a serial port."""

    def __init__(self, serial_port: Optional[str] = None) -> None:
        """Open the supply on `serial_port` (e.g. "COM5", "/dev/ttyACM0"); without it, the first one found."""
    @staticmethod
    def list_power_supplies() -> List[str]:
        """The port names of the supplies found; empty if there is none."""
    def execute(self, command: str) -> bytes:
        """Send `command` as it is; returns the answer's bytes (empty if the supply does not answer)."""
    @property
    def voltage(self) -> float:
        """Read: the measured output voltage in volts. Write: the voltage setpoint."""
    @voltage.setter
    def voltage(self, v: float) -> None: ...
    @property
    def current(self) -> float:
        """Read: the measured output current in amperes. Write: the current limit (setpoint)."""
    @current.setter
    def current(self, i: float) -> None: ...
    @property
    def measured_voltage(self) -> float:
        """The measured output voltage in volts (the same as reading `voltage`)."""
    @property
    def measured_current(self) -> float:
        """The measured output current in amperes (the same as reading `current`)."""
    @property
    def idn(self) -> str:
        """Maker, model, firmware version and serial number in one line. Keep it out of public logs."""
    @property
    def status(self) -> str:
        """Measured values, setpoints (in parentheses), mode, beep, output and protection state: one line
        per channel (one line for a supply with one channel)."""
    def enable(self) -> None:
        """Switch the output on."""
    def disable(self) -> None:
        """Switch the output off."""
    def is_on(self) -> bool:
        """True if the output is on."""
    def is_off(self) -> bool:
        """True if the output is off."""
    @property
    def beep(self) -> bool:
        """The beep of the panel: on (True) or off."""
    @beep.setter
    def beep(self, enable: bool) -> None: ...
    @property
    def mode(self) -> Mode:
        """The regulation mode of the output: `Mode.CV`, `Mode.CC` or `Mode.OUTPUT_OFF`."""
    def save(self, id: int) -> None:
        """Store the panel settings in memory `id` (1 to 5)."""
    def load(self, id: int) -> None:
        """Recall the settings of memory `id` (1 to 5)."""
    @property
    def ocp(self) -> bool:
        """Over-current protection: on (True) or off. Reading it is new in 0.8.2."""
    @ocp.setter
    def ocp(self, enable: bool) -> None: ...
    @property
    def ovp(self) -> bool:
        """Over-voltage protection: on (True) or off. Reading it is new in 0.8.2."""
    @ovp.setter
    def ovp(self, enable: bool) -> None: ...
