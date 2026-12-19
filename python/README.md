# psuctl — Python library for Korad KA3005P and compatible bench power supplies
This Python library provides a high-level interface to control Korad, Tenma, RS, Velleman, Stamos, and other compatible power supplies via their serial interface. It is built on top of the Rust library [psuctl](https://crates.io/crates/psuctl).

`psuctl` is a fork of the `ka3005p` package. From 0.8.0 on its module is imported as `psuctl`
(`from psuctl import PowerSupply`); the classes and methods are the same. Coming from `ka3005p`:
uninstall it (`pip uninstall ka3005p`) and install psuctl. From 0.8.1 on your scripts run
unchanged: `from ka3005p import PowerSupply` still works and gives a `DeprecationWarning` that
the module is now `psuctl`. (Both packages provide a module `ka3005p`, so do not keep both
installed.) The package brings type information (`.pyi`), so editors and type checkers know its
classes.
Source and fork notes: https://github.com/blessia-blessini/psuctl

## Installation
Make sure you have Python 3.8 or higher installed. You can install the library from PyPI (the
Python Package Index) by running the following command in your terminal:

```bash
pip install psuctl
```
On Linux the ready-built package needs the system C library glibc 2.35 or newer (Ubuntu 22.04,
Debian 12 or newer). On an older system pip builds psuctl from source instead, which needs Rust;
see [Troubleshooting](#troubleshooting) if that fails.

## How to use psuctl

Connect the supply (USB) and switch it on first.

```python
from psuctl import PowerSupply

# List connected power supplies: a list of port names, e.g. ["COM5"] or ["/dev/ttyACM0"];
# empty if none is found
devices = PowerSupply.list_power_supplies()

# Take control over a power supply
#
# Attention: Only one handle at a time may exist for a single power supply; it is closed
#            when the object is deleted (del power_supply) or no longer referenced.
#            A handle may only be used from the Python thread that created it;
#            using it from another thread raises pyo3_runtime.PanicException,
#            which derives from BaseException ("except Exception" does not catch it).
#
# Without a parameter the first power supply found is used (raises psuctl.PsuError if there is none, see below);
# or name the port: PowerSupply(devices[0]), PowerSupply("COM5").
power_supply = PowerSupply()


# Prepare output voltage and current (the setpoints)
power_supply.voltage = 12.0
power_supply.current = 0.5

# Store the current settings in memory slot 1 (of 1 to 5); seen on a KA3005P:
# storing switches the output off, so store before switching on
power_supply.save(1)

# Turn on the output
power_supply.enable()

# Read the measured voltage and current (not the setpoints; the setpoints can be read
# only as part of the status string below). Each is one question to the supply;
# measured_voltage and measured_current are the same values under a clearer name.
v = power_supply.voltage
a = power_supply.current

# What the supply says it is, e.g. "KORAD KA3005P V6.1 SN:..." - it holds the serial
# number, so keep it out of public logs
name = power_supply.idn

# Everything at once, as one string: measured values, setpoints (in parentheses), mode, beep,
# output and protection state, e.g.
# "Voltage:  5.00 ( 5.00), Current: 0.100 (0.500), CH1: Cv, Beep: On, Output: On, OCP: Off, OVP: Off"
# (a supply with a second channel adds a second line; the line changed in 0.8.2, see the
# section on status in the main README, https://github.com/blessia-blessini/psuctl#how-to-use-psuctl)
print(power_supply.status)

# Turn off the output
power_supply.disable()

# Load settings from memory slot 2
power_supply.load(2)
```
Errors (no supply found, a port that cannot be opened, an answer that cannot be read) raise a
`psuctl.PsuError` with an error message.
`PsuError` derives from `Exception`, so `except Exception` catches it as before; up to 0.8.1 the
errors were a plain `Exception`. To catch only the errors of the supply:

```python
from psuctl import PowerSupply, PsuError

try:
    power_supply = PowerSupply("COM5")
except PsuError as error:
    print("no supply:", error)
```

`save` and `load` refuse a memory outside 1 to 5 with a `PsuError`, and send nothing.
`help(PowerSupply)` in Python lists every method and property.
Also: `power_supply.is_on()` / `is_off()` (the output state), `power_supply.beep` (`True`/`False`, read and set),
`power_supply.ovp` and `power_supply.ocp` (`True`/`False`, read and set: over-voltage and over-current
protection; `True` makes the supply switch its output off above the limit; up to 0.8.1 they could
only be set).

The regulation mode can be read too (from 0.8.2 on), with one question to the supply:

```python
from psuctl import Mode

if power_supply.mode == Mode.CC:   # constant current: the load is at the current limit
    print("current limit reached")
# Mode.CV: constant voltage, the output is at its voltage setpoint
# Mode.OUTPUT_OFF: the output is off, nothing is regulated
```

## Troubleshooting

**Linux: `Permission denied` when opening the port.** `PowerSupply.list_power_supplies()` finds the supply,
but `PowerSupply(...)` fails: your user may not open the serial device. It belongs to the group
`dialout` (on some systems `uucp`; `ls -l /dev/ttyACM0` shows it). Add yourself once:
```bash
sudo usermod -aG dialout "$USER"
```
Then **log out and log in again, or restart** — the new group counts only for new logins; until
then the error stays. `groups` must list `dialout` afterwards.

**`No module named 'psuctl'` although `pip install psuctl` ran.** psuctl was installed into a
different Python than the one that runs your script (system Python vs. a virtual environment
(venv), or a venv whose `pip` step failed). Use the same interpreter for both and check it:
```bash
python3 -m venv ~/psuctl-venv                 # Debian/Ubuntu: needs the package python3-venv
~/psuctl-venv/bin/python -m pip install psuctl
~/psuctl-venv/bin/python -m pip show psuctl   # must print "Name: psuctl"
~/psuctl-venv/bin/python your_script.py
```
Windows (PowerShell):
```powershell
py -3 -m venv $HOME\psuctl-venv
& $HOME\psuctl-venv\Scripts\python.exe -m pip install psuctl
& $HOME\psuctl-venv\Scripts\python.exe -m pip show psuctl   # must print "Name: psuctl"
& $HOME\psuctl-venv\Scripts\python.exe your_script.py
```
If `python3 -m venv` printed a warning about `ensurepip`, the venv has no `pip`: install
`python3-venv` (`sudo apt install python3-venv`), delete the venv folder and create it again.

**Older Linux: `pip install psuctl` fails with an error about Rust or Cargo, or the import fails
with `version 'GLIBC_2.3x' not found`.** The ready-built package needs glibc 2.35 or newer
(`ldd --version` shows yours). On an older system pip falls back to building psuctl from source:
install what [Building from Source](#building-from-source) lists (Rust, the Python development
headers), then build and install it from the source package (this also replaces an installed
ready-built package):
```bash
pip install --force-reinstall --no-binary psuctl psuctl
```

## Building from Source
If you need to build the library from the source, you'll need the Python development headers
(Debian/Ubuntu: `sudo apt install python3-dev`) and [Rust](https://rustup.rs) installed.
On Windows (MSVC, the Microsoft Visual C++ Rust toolchain) you also need the Visual Studio Build Tools with the
"Desktop development with C++" workload, which provides the linker `link.exe`.

1. Clone the repository:
   ```bash
   git clone https://github.com/blessia-blessini/psuctl.git
   cd psuctl
   ```

2. Create a virtual environment (venv) in the repository and activate it.
   Everything below — maturin (the build tool for Python packages written in Rust) and the
   built `psuctl` module — is installed **into this venv only**, not into your system Python. `maturin develop`
   refuses to run without an active venv. The folder `.venv/` is git-ignored;
   delete it to start from scratch.

   Windows (PowerShell):
   ```powershell
   py -3 -m venv .venv
   .\.venv\Scripts\Activate.ps1
   # if PowerShell blocks the script:
   #   Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass
   ```

   Linux / macOS:
   ```bash
   python3 -m venv .venv
   source .venv/bin/activate
   ```

   The prompt now starts with `(.venv)`. Each new terminal needs the activate
   step again; `deactivate` leaves the venv.

3. Install maturin into the venv, then build and install the module into it:
   ```bash
   python -m pip install --upgrade pip
   python -m pip install "maturin>=1.5,<2.0"
   maturin develop --release
   ```

4. Check that it imports (with the power supply plugged in, the list is not empty):
   ```bash
   python -c "from psuctl import PowerSupply; print(PowerSupply.list_power_supplies())"
   ```

   Without activating, the venv's interpreter can also be called directly:
   `.\.venv\Scripts\python.exe your_script.py` (Windows) or
   `.venv/bin/python your_script.py` (Linux / macOS).

5. To build a wheel (an installable package file) for another Python environment, or another
   computer with the same operating system and processor type:
   ```bash
   maturin build --release
   ```
   The wheel lands in `target/wheels/`. Install it in the other environment; it works with
   every Python from 3.8 on (one wheel for all versions: it uses Python's stable binary
   interface, "abi3").
   On Linux / macOS the shell expands the `*`:
   ```bash
   python -m pip install target/wheels/psuctl-*.whl
   ```
   Windows PowerShell does not expand `*` for programs such as `python`, so let
   PowerShell resolve the file name first (or type it out):
   ```powershell
   python -m pip install (Get-ChildItem target\wheels\psuctl-*.whl).FullName
   ```
   If `target/wheels/` holds more than one wheel, give the exact file name.

## License
This project is licensed under either of
                                                                                                                 
- Apache License, Version 2.0 ([LICENSE-APACHE](https://github.com/blessia-blessini/psuctl/blob/dev/LICENSE-APACHE) or [http://www.apache.org/licenses/LICENSE-2.0](http://www.apache.org/licenses/LICENSE-2.0))
                                                                                                                 
- MIT license ([LICENSE](https://github.com/blessia-blessini/psuctl/blob/dev/LICENSE) or [http://opensource.org/licenses/MIT](http://opensource.org/licenses/MIT))
                                                                                                                 
at your option.
