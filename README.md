[![CI](https://github.com/blessia-blessini/psuctl/actions/workflows/ci.yml/badge.svg)](https://github.com/blessia-blessini/psuctl/actions/workflows/ci.yml)
[![Crates.io](https://img.shields.io/crates/v/psuctl.svg)](https://crates.io/crates/psuctl)
[![PyPI](https://img.shields.io/pypi/v/psuctl.svg)](https://pypi.org/project/psuctl/)
[![documentation](https://docs.rs/psuctl/badge.svg)](https://docs.rs/psuctl)
![License](https://img.shields.io/crates/l/psuctl)

# psuctl (formerly KA3005P)
Command-line tool, Rust library and Python module to control bench power supplies made by Korad,
Tenma, RS, Velleman, Stamos (and compatible clones) via their serial interface.

> **About this fork.** This repository is a fork of
> [Nicoretti/ka3005p](https://github.com/Nicoretti/ka3005p), branched at its release `0.7.0`
> (commit `ae48c1f`); the full upstream history is kept. It adds automatic builds and tests on every
> change (continuous integration, CI) for Windows, macOS and Linux, release downloads, basic
> start-up checks (smoke tests) and fixes — see the commit history after `0.7.0`.
> It is maintained independently and is not affiliated with or endorsed by the upstream maintainer,
> nor by Korad, Tenma, RS, Velleman or Stamos. Brand and model names are trademarks of their owners
> and are used here only to name the power supplies this tool works with.

New to psuctl? Start with [Installation](#installation). Coming from `ka3005p` or psuctl 0.7? See
[Moving from ka3005p](#moving-from-ka3005p) below.

<p align="center">
    <img src="https://raw.githubusercontent.com/blessia-blessini/psuctl/dev/KA3005P.png" width="50%" height="50%">
</p>

## Installation

**Windows:** get the command-line tool (CLI) from the [Microsoft Store](https://apps.microsoft.com/detail/9N231281312K)
(the store page, or the button below, which starts the Store's installer) — that is all you need to
use `psuctl` in a terminal. For **macOS** and **Linux**, and to use psuctl from **Rust** or
**Python**, see below.

<p align="left">
  <a href="https://get.microsoft.com/installer/download/9n231281312k?referrer=appbadge">
    <img src="https://get.microsoft.com/images/en-us%20light.svg" alt="Get it from Microsoft" width="200"/>
  </a>
</p>

**With winget** (the Windows Package Manager, part of Windows 10 and 11), the same Store app
installs from a terminal:

```powershell
winget install --id 9N231281312K --source msstore
# in a script: accept the terms of the Store source and of the app without asking
winget install --id 9N231281312K --source msstore --accept-source-agreements --accept-package-agreements
```

It needs no Microsoft account; on a PC where the administrator blocks the Store, it is blocked too.

**Driver:** a USB driver from the maker of the supply seems not to be needed on Windows —
psuctl works fully without installing it (tried on Windows 11 with a KA3005P, which then uses
Windows' own driver, "USB Serial Device").

### Other ways to install

- **Before you start:** the download (next point) needs nothing else. For `cargo install`, install
  [Rust](https://rustup.rs) first (it comes with `cargo`); for `pip install`, install
  [Python](https://www.python.org/downloads/) (it comes with `pip`).
- **Download:** the [latest release](https://github.com/blessia-blessini/psuctl/releases/latest) has the CLI for Windows, macOS and
  Linux (x64: most PCs; arm64: ARM computers; for macOS one file for both Intel and Apple
  Silicon) and, as its
  release notes, a table that says which file you need and how to run it.
- **With Rust:** `cargo install psuctl` installs the command `psuctl` (to use psuctl as a Rust
  library in your own project, see *From Rust* below).
- **Python:** `pip install psuctl` (Python 3.8 or newer), then `from psuctl import PowerSupply`
  in your Python code (see *From Python* below).

Linux: the ready-built CLI files and Python packages (wheels, `.whl`) need the system C library
glibc 2.35 or newer (Ubuntu 22.04, Debian 12 or newer; `ldd --version` prints yours), and no
other library. On an older system, build the CLI on that system instead: `cargo install psuctl` (Python: `pip` then
builds the package from source by itself, which needs Rust; see [python/README.md](https://github.com/blessia-blessini/psuctl/blob/dev/python/README.md)).

**Linux: permission for the serial port.** The supply appears as a serial device, usually
`/dev/ttyACM0` (or `/dev/ttyUSB0` with a USB-RS232 adapter). Such devices belong to the group
`dialout`, and only its members may open them. Without that membership, `psuctl list` still finds the supply
(it needs no access), but every command that talks to it stops with `Permission denied` and a
hint on what to do. Add your user to the group once:
```bash
ls -l /dev/ttyACM0                  # with the supply plugged in and on: the group, e.g. "root dialout"
sudo usermod -aG dialout "$USER"    # -a: add to the group, keep the others
```
Then **log out and log in again, or restart**: group changes count only for new logins — until
then, even after `usermod`, `Permission denied` stays. (`newgrp dialout` gives one terminal the
group at once.) `groups` must now list `dialout`. On Arch Linux and some others the group is
called `uucp`; use the group that `ls -l` shows. No `sudo` is needed to run psuctl itself.

**Python: `No module named 'psuctl'`** although `pip install psuctl` ran — psuctl went into a
different Python than the one running your script. See
[python/README.md — Troubleshooting](https://github.com/blessia-blessini/psuctl/blob/dev/python/README.md#troubleshooting).

## Known working power supplies
If this tool works for you, please open an issue or a pull request to add your device to this list:
 * Korad KA3005P
 * Korad KD3005P
 * Tenma 72-2540
 * RS PRO RS6005p

## How to use psuctl

First install psuctl (see [Installation](#installation) above; on Linux also its paragraph on the
permission for the serial port). Connect the supply by USB (or by its RS-232 serial
socket, through a USB-to-RS-232 adapter) and switch it on. Every command finds a USB-connected
supply by itself if it has Korad's USB vendor id (the number a USB device reports for its maker:
0x0416; Korad and its clones). If yours is not
found, or with several supplies, or with an RS-232 adapter, give the port with `-d <port>`
(`--device`), **before** the command: `psuctl -d COM5 status`. `psuctl list --verbose` shows the
port names, e.g. `COM5` on Windows, `/dev/ttyACM0` on Linux, `/dev/cu.usbmodem…` on macOS.

```text
> psuctl --help
Usage: psuctl [OPTIONS] <COMMAND>

Commands:
  power        Turns on or off the output of the power supply
  status       Return status information about the power supply
  idn          Print maker, model, firmware and serial number (keep it out of public logs)
  measure      Print one measured value as a plain number, for scripts
  voltage      Set the voltage of the output (setpoint)
  current      Set the current limit of the output (setpoint)
  save         Save the current panel settings to a memory (1 to 5)
  load         Load the settings stored in a memory (1 to 5)
  ocp          Enable/Disable over current protection
  ovp          Enable/Disable over voltage protection
  beep         Enable/Disable Beep
  list         list possible power supply devices
  interactive  Read commands from stdin and execute them
  help         Print this message or the help of the given subcommand(s)

Options:
  -d, --device <DEVICE>  Manually select power supply serial device
  -h, --help             Print help
  -V, --version          Print version
```
(The command names and options are upstream's, so that scripts and habits keep working.)
A *setpoint* is the value the supply aims for: the voltage it holds, and the current it lets
through at most. `voltage` and `current` set them on the panel; `save` stores the panel settings
in one of the supply's memories 1 to 5.

**Everyday commands**

```bash
psuctl list                    # supplies found by their USB vendor id, with port name (e.g. COM5) - see below
psuctl list --verbose          # every serial port, also RS232 adapters
psuctl status                  # measured and set values, mode, output state (example below)
psuctl measure voltage         # only the measured voltage, as a plain number: 5.00 (and: measure current,
                               #   0.500). Two calls are about 0.1 s apart, so their product is not an
                               #   exact power reading under a changing load
psuctl idn                     # what the supply says it is: maker, model, firmware and serial number
                               #   (keep the serial number out of public logs and screenshots)
psuctl voltage 5.0             # voltage setpoint, in volts
psuctl current 0.5             # current limit, amperes
psuctl save 1                  # store the panel settings in memory 1..5 (psuctl load 1: recall);
                               #   seen on a KA3005P: storing switches the output off. save and
                               #   load refuse a number outside 1..5 and send nothing
psuctl power on                # output on (and: power off)
psuctl ovp on                  # over-voltage protection on/off: the supply switches its output
                               #   off when the voltage goes above its protection limit (ocp: the
                               #   same for the current); which limit: see your supply's manual
psuctl -d COM5 status          # a port by hand (Linux: -d /dev/ttyACM0)
psuctl voltage --help          # help for one command
```

`list` prints, for each supply, the raw record of its serial port (vid and pid: the USB vendor and
product id), over several lines:

```text
[ SerialPortInfo { port_name: "COM5", port_type: UsbPort( UsbPortInfo { vid: 0x0416, pid: 0x5011,
  serial_number: Some("…"), manufacturer: Some("www.KORAD.com.cn"), product: Some("…") } ) } ]
```
(shortened; the real output puts each field on its own line). It contains the USB serial number of
your supply: hide it before you share the output. For a plain list of port names, use
`PowerSupply.list_power_supplies()` from Python (below).

`status` prints the measured values and, in parentheses, the setpoints:

```text
Voltage:  5.00 ( 5.00), Current: 0.100 (0.500), CH1: Cv, Beep: On, Output: On, OCP: Off, OVP: Off
```
`CH1` is the mode of channel 1: `Cv`, the supply holds the voltage (constant voltage); `Cc`, the
load takes the full current limit and the supply holds the current (constant current);
`OutputOFF`, the output is off and nothing is regulated. `OCP` / `OVP`: whether the over-current
and over-voltage protection are on.

A supply with a second channel gets a second line, `Voltage: …, Current: …, CH2: …`. psuctl
takes the number of channels from the model name the supply reports (two for a KA3305P, one for
every other); the second line is not tested on a real two-channel supply.

Changed in 0.8.2: up to 0.8.1 the line read `…, CH1: Cv, CH2: Cv Lock: Unlocked, Beep: On,
Output: Off`. `Lock` is gone because the status bit behind it turned out to be the over-current
protection (measured on a KA3005P, firmware V6.1; locking the panel changes no status bit there);
`OCP` and `OVP` are new; `CH2` left the first line; and `CH1` showed `Cc` while the output was off. A script that reads the line by position or looks
for `Lock:` needs adapting.

**Exit codes** (every command): 0 means done; 1 means an error (for example no supply found), with
the message on the error output (stderr); 2 means wrong usage.

**What a command sends and receives:** set the environment variable `RUST_LOG` to `debug`, and
psuctl logs each exchange with the supply to the terminal (Linux, macOS: `RUST_LOG=debug psuctl
status`; PowerShell: `$env:RUST_LOG="debug"`, then `psuctl status`; Command Prompt:
`set RUST_LOG=debug`, then `psuctl status`).

**From Python** (`pip install psuctl`):

```python
from psuctl import PowerSupply

print(PowerSupply.list_power_supplies())   # e.g. ['COM5']
ps = PowerSupply()                         # first supply found; or PowerSupply("COM5")
ps.voltage = 5.0
ps.current = 0.5
ps.enable()                                # output on; ps.disable() switches it off
print(ps.status)
```
Only one `PowerSupply` may be open per supply at a time (`del ps` closes it), and it may be used
only from the thread that created it (from another thread it raises
`pyo3_runtime.PanicException`, which `except Exception` does not catch).
More:
[python/README.md](https://github.com/blessia-blessini/psuctl/blob/dev/python/README.md).

**From Rust** (run `cargo add psuctl anyhow` in your Rust project's folder; the example uses
`anyhow` for its error type):

```rust
use psuctl::{find_serial_port, Command, Switch};

fn main() -> anyhow::Result<()> {
    let mut psu = find_serial_port()?;          // a PowerSupply; or psuctl::PowerSupply::new("COM5")?
    psu.execute(Command::Voltage(5.0))?;
    psu.execute(Command::Current(0.5))?;
    psu.execute(Command::Power(Switch::On))?;
    println!("{}", psu.status()?);
    Ok(())
}
```
Library reference (API documentation): [docs.rs/psuctl](https://docs.rs/psuctl).

From 0.8.1 on you can also give psuctl a data transport of your own — a simulated supply for your
tests, a network bridge, another kind of port: implement the trait (Rust's word for an
interface) `IPsuDataTransport`, which has one method, and pass it to
`PowerSupply::new_from_transport`. The interface is the communication line only: the supply behind
it must still understand the KA3005P commands. A complete example and the rules for the method:
[ARCHITECTURE.md, section 2a](https://github.com/blessia-blessini/psuctl/blob/dev/ARCHITECTURE.md#2a-the-data-transport-interface);
the same example is in the [library reference](https://docs.rs/psuctl) under `new_from_transport`.

## Interactive Mode
`psuctl interactive` reads commands from its input, one per line, written as on the command line
without `psuctl`, and sends each one to the supply as soon as its line arrives. From 0.8.1 on the
commands that read (`status`, `measure`, `idn`) work there too and print their answer at once.
A line with `list` or `interactive` ends it with an error. Run it alone and
type the commands; the end of the input finishes it (Linux, macOS: Ctrl+D; Windows: Ctrl+Z, then
Enter). Or pipe the commands in:

```bash
printf "voltage 5.0\ncurrent 0.5\npower on\n" | psuctl interactive          # Linux, macOS
"voltage 5.0", "current 0.5", "power on" | psuctl interactive               # PowerShell
```

This can be used, for example, for an automated voltage ramp. The script
[`scripts/ramp.py`](https://github.com/blessia-blessini/psuctl/blob/dev/scripts/ramp.py) is not
installed with psuctl: download it from that page (or clone the repository). It prints such
commands: the voltage rises from 10 V (`-f`, from) to 20 V (`-t`, to) within 10 seconds (`-p`,
period; `-l` repeats it until you press Ctrl+C). Disconnect anything that must not see 20 V first.

```bash
python3 -u ramp.py -f 10 -t 20 -p 10 | psuctl interactive   # in the folder of ramp.py; Windows: py -3 -u
```
(`-u`: Python passes each line on at once; without it the lines wait in a buffer and reach the
supply all at the end.)

## Moving from ka3005p
From 0.8.0 on, the name is `psuctl` everywhere. Code written for `ka3005p` 0.7 keeps working
(from 0.8.1 on without any change to it; the old names give a deprecation warning):

| | Upstream `ka3005p` 0.7 and psuctl 0.7.x | psuctl 0.8 |
| :--- | :--- | :--- |
| Command line | `ka3005p status` | `psuctl status` — the commands and options are the same |
| Rust | `use ka3005p::{Ka3005p, …}` | `psuctl = "0.8"` in your project's `Cargo.toml` (or `cargo add psuctl`), then `use psuctl::{PowerSupply, …}` |
| Python | `from ka3005p import PowerSupply` | `pip install psuctl`, then `from psuctl import PowerSupply` |

**Without changing your code** (psuctl 0.8.1 or newer):

- Rust: change only the dependency line in your `Cargo.toml` to
  `ka3005p = { package = "psuctl", version = "0.8.1" }`. Your `use ka3005p::{Ka3005p, …}` lines
  stay; the compiler warns that `Ka3005p` is now `PowerSupply`.
- Python: `pip uninstall ka3005p`, then `pip install psuctl`. `from ka3005p import PowerSupply`
  keeps working and warns that the module is now `psuctl`. Uninstall upstream's `ka3005p` package
  first: both provide a module of that name, and the one installed last would win.
- Command line: the command is `psuctl` only; in scripts, replace `ka3005p` by `psuctl` (the
  subcommands and options are the same). psuctl 0.7.53 is the last version with a `ka3005p`
  command.

When you touch the code anyway, replace `ka3005p` by `psuctl` and, in Rust, `Ka3005p` by
`PowerSupply`.

## Development
Building psuctl from source, the Python bindings, the smoke tests, CI and releasing, and the
third-party licence notices: [DEVELOPMENT.md](https://github.com/blessia-blessini/psuctl/blob/dev/DEVELOPMENT.md).
How psuctl works inside (parts, the data transport interface, protocol, tests; with diagrams): [ARCHITECTURE.md](https://github.com/blessia-blessini/psuctl/blob/dev/ARCHITECTURE.md).

## License
Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](https://github.com/blessia-blessini/psuctl/blob/dev/LICENSE-APACHE) or
  https://www.apache.org/licenses/LICENSE-2.0)

- MIT license ([LICENSE](https://github.com/blessia-blessini/psuctl/blob/dev/LICENSE) or https://opensource.org/licenses/MIT)

at your option.

Contributing: pull requests need the [Contributor Licence Agreement](https://github.com/blessia-blessini/psuctl/blob/dev/CLA.md) (one comment on your
first pull request). Privacy: psuctl collects no data at all, see [PRIVACY.md](https://github.com/blessia-blessini/psuctl/blob/dev/PRIVACY.md).
Security: report vulnerabilities privately, see [SECURITY.md](https://github.com/blessia-blessini/psuctl/blob/dev/SECURITY.md).
