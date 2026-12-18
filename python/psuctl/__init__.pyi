# Type information for editors and type checkers. The class itself is in the
# native module psuctl.psuctl (built from src/py_module.rs); scripts/smoke_test.py
# checks that this file names exactly the public members of that class.
from typing import List, Optional

__all__ = ["PowerSupply"]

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
        """Measured values, setpoints (in parentheses), mode, lock, beep and output state as one line."""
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
    def save(self, id: int) -> None:
        """Store the panel settings in memory `id` (1 to 5)."""
    def load(self, id: int) -> None:
        """Recall the settings of memory `id` (1 to 5)."""
    # ocp and ovp can only be written: power_supply.ocp = True
    def _set_ocp(self, enable: bool) -> None: ...
    def _set_ovp(self, enable: bool) -> None: ...
    ocp = property(None, _set_ocp, doc="Write only: over-current protection on (True) or off.")
    ovp = property(None, _set_ovp, doc="Write only: over-voltage protection on (True) or off.")
