[![CI](https://github.com/blessia-blessini/psuctl/actions/workflows/ci.yml/badge.svg)](https://github.com/blessia-blessini/psuctl/actions/workflows/ci.yml)
[![Crates.io](https://img.shields.io/crates/v/psuctl.svg)](https://crates.io/crates/psuctl)
[![PyPI](https://img.shields.io/pypi/v/psuctl.svg)](https://pypi.org/project/psuctl/)
[![documentation](https://docs.rs/psuctl/badge.svg)](https://docs.rs/psuctl)
![License](https://img.shields.io/crates/l/psuctl)

# psuctl (formerly KA3005P)
Command line tool to control power supplies created by Korad, Tenma, RS, Velleman, Stamos, (and other clones) via their serial interface.

> **About this fork.** This repository is a fork of
> [Nicoretti/ka3005p](https://github.com/Nicoretti/ka3005p), branched at its release `0.7.0`
> (commit `ae48c1f`); the full upstream history is kept. It adds CI for Windows, macOS and Linux,
> release downloads, smoke tests and fixes — see the commit history after `0.7.0`.
> It is maintained independently and is not affiliated with or endorsed by the upstream maintainer,
> nor by Korad, Tenma, RS, Velleman or Stamos. Brand and model names are trademarks of their owners
> and are used here only to name the power supplies this tool works with.

Published as **`psuctl`** — a drop-in replacement for `ka3005p` 0.7:

| | Upstream `ka3005p` 0.7 | This fork, `psuctl` |
| :--- | :--- | :--- |
| Command line | `ka3005p status` | `psuctl status` — and `ka3005p status` still works |
| Rust | `ka3005p = "0.7"` | `ka3005p = { package = "psuctl", version = "0.7.53" }` — your `use ka3005p::…` stays |
| Python | `pip install ka3005p` | `pip install psuctl` — your `import ka3005p` stays |

Install only one of the two Python packages: both provide the module `ka3005p`.

> **Coming in 0.8.0:** the names become `psuctl` everywhere (`use psuctl::…`, `import psuctl`).
> All 0.7.x versions keep the old name `ka3005p`, so that they stay drop-in replacements.

<p align="center">
    <img src="https://raw.githubusercontent.com/blessia-blessini/psuctl/dev/KA3005P.png" width="50%" height="50%">
</p>

## How to use psuctl

Connect the supply by USB (or RS232) and switch it on. Every command finds the supply by itself;
with several supplies, or an RS232 adapter, name the port with `-d`.
`psuctl` and `ka3005p` are the same program: use either name.

```text
> psuctl --help
Usage: psuctl [OPTIONS] <COMMAND>

Commands:
  power        Turns on or off the ouput of the power supply
  status       Return status inforation about the power spply
  voltage      Set the voltage of the ouput or config
  current      Set the current of the ouput or config
  save         Saves current pannel settings to specified config
  load         Loads config settings of specified no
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
(The texts are upstream's, kept word for word so that scripts and habits keep working.)

**Everyday commands**

```bash
psuctl list                    # supplies found by their USB id, with port name (e.g. COM5) - see below
psuctl list --verbose          # every serial port, also RS232 adapters
psuctl status                  # measured and set values, mode, output state (example below)
psuctl voltage 5.0             # voltage setpoint, volts
psuctl current 0.5             # current limit, amperes
psuctl save 1                  # store the panel settings in memory 1..5 (load 1: recall);
                               #   seen on a KA3005P: storing switches the output off
psuctl power on                # output on (and: power off)
psuctl ovp on                  # over-voltage protection on/off (ocp: over-current)
psuctl -d COM5 status          # a port by hand (Linux: -d /dev/ttyACM0)
psuctl voltage --help          # help for one command
```

`list` prints, for each supply, a Rust debug listing over several lines:

```text
[ SerialPortInfo { port_name: "COM5", port_type: UsbPort( UsbPortInfo { vid: 0x0416, pid: 0x5011,
  serial_number: Some("…"), manufacturer: Some("www.KORAD.com.cn"), product: Some("…") } ) } ]
```
(shortened; the real output puts each field on its own line). It contains the USB serial number of
your supply: hide it before you share the output. Only the port names: `PowerSupply.list_power_supplies()`
from Python (below).

`status` prints the measured values and, in brackets, the setpoints:

```text
Voltage:  5.00 ( 5.00), Current: 0.000 (0.500), CH1: Cv, CH2: Cv Lock: Unlocked, Beep: On, Output: Off
```
`Cv` / `Cc`: the supply regulates the voltage (constant voltage) or limits the current
(constant current). Exit code 0 means done; 1 means an error (for example no supply found),
with the message on stderr; 2 means wrong usage.

**From Python** (`pip install psuctl`; the module is `ka3005p`, as upstream):

```python
from ka3005p import PowerSupply  # from psuctl in future versions, old name kept for drop-in replacement in versions before 0.8.0

print(PowerSupply.list_power_supplies())   # e.g. ['COM5']
ps = PowerSupply()                         # first supply found; or PowerSupply("COM5")
ps.voltage = 5.0
ps.current = 0.5
ps.enable()                                # output on; ps.disable() switches it off
print(ps.status)
```
A `PowerSupply` may be used only from the thread that created it. More:
[python/README.md](https://github.com/blessia-blessini/psuctl/blob/dev/python/README.md).

**From Rust** (`ka3005p = { package = "psuctl", version = "0.7.53" }`):

```rust
use ka3005p::{find_serial_port, Command, Switch};  // psuctl in future versions, old name kept for drop-in replacement in versions before 0.8.0

fn main() -> anyhow::Result<()> {
    let mut psu = find_serial_port()?;          // or ka3005p::Ka3005p::new("COM5")?
    psu.execute(Command::Voltage(5.0))?;
    psu.execute(Command::Current(0.5))?;
    psu.execute(Command::Power(Switch::On))?;
    println!("{}", psu.status()?);
    Ok(())
}
```
API documentation: [docs.rs/psuctl](https://docs.rs/psuctl).

## Installation

**Windows:** get the CLI from the [Microsoft Store](https://apps.microsoft.com/detail/9N231281312K) —
that is all you need to use `psuctl` from the command line (CLI on Windows). For **macOS** and **Linux**, and to use
psuctl from **Rust** or **Python**, see below.

<p align="left">
  <a href="https://get.microsoft.com/installer/download/9n231281312k?referrer=appbadge">
    <img src="https://get.microsoft.com/images/en-us%20light.svg" alt="Get it from Microsoft" width="200"/>
  </a>
</p>

### Other ways to install

- **Before you start:** the download needs nothing else. For `cargo install` install
  [Rust](https://rustup.rs) first; for `pip install` install [Python](https://www.python.org/downloads/)
  (it comes with pip).
- **Download:** the [latest release](https://github.com/blessia-blessini/psuctl/releases/latest) has the CLI for Windows, macOS and
  Linux (x64 and arm64) and a page that says which file you need.
- **With Rust:** `cargo install psuctl` installs both commands, `psuctl` and `ka3005p`.
- **Python:** `pip install psuctl` (Python 3.8 or newer), then `import ka3005p` (`import psuctl` from 0.8.0 on).

Linux: the binaries and wheels need glibc 2.35 or newer (Ubuntu 22.04, Debian 12 or newer)
and nothing else.

**Linux: permission for the serial port.** The supply appears as a serial device, usually
`/dev/ttyACM0` (or `/dev/ttyUSB0` with a USB-RS232 adapter). Such devices belong to the group
`dialout`, and only its members may open them. Without it, `psuctl list` still finds the supply
(it needs no access), but every command that talks to it stops with `Permission denied` and a
hint on what to do. Add your user to the group once:
```bash
ls -l /dev/ttyACM0                  # shows the group of the device, e.g. "root dialout"
sudo usermod -aG dialout "$USER"    # -a: add to the group, keep the others
```
Then **log out and log in again, or restart**: group changes count only for new logins — until
then, even after `usermod`, `Permission denied` stays. (`newgrp dialout` gives one terminal the
group at once.) `groups` must now list `dialout`. On Arch Linux and some others the group is
called `uucp`; use the group that `ls -l` shows. No `sudo` is needed to run psuctl itself.

**Python: `No module named 'ka3005p'`** although `pip install psuctl` ran — psuctl went into a
different Python than the one running your script. See
[python/README.md — Troubleshooting](https://github.com/blessia-blessini/psuctl/blob/dev/python/README.md#troubleshooting).

## Building
```bash
git clone https://github.com/blessia-blessini/psuctl.git
cd psuctl
cargo build --release
```
This builds `target/release/psuctl` and `target/release/ka3005p` (`.exe` on Windows), the same
program under both names. No system library is needed: on Linux the supply is detected
through `/sys/class/tty`, without libudev.

## Python bindings
The Python module is built from this repository with [maturin](https://www.maturin.rs)
inside a **virtual environment (venv)** in `.venv/`: maturin and the module are installed
into the venv only, never into the system Python. Step-by-step instructions for
Windows and Linux: [python/README.md — Building from Source](https://github.com/blessia-blessini/psuctl/blob/dev/python/README.md#building-from-source).

The code is `src/py_module.rs`, behind the Cargo feature `python_module` (as upstream). maturin
builds the wheel from the small crate `python-module/`, which only switches that feature on; it
is not published, but being part of the Cargo workspace it lets tools that ignore optional
features (the FOSS scan) see pyo3 and everything else compiled into the wheel.
Rust projects that switch `python_module` on themselves get pyo3 **0.29** (upstream 0.7.0 used
0.27; raised for security fixes), so their own pyo3 must be 0.29 as well.

## Smoke tests
`scripts/smoke_test.py` (Python 3.8+, standard library only) runs elementary checks
against a built CLI and, with `--python`, the installed Python module.

**Without hardware** — what CI runs: version, help, `list`, exit code 2 on bad usage,
exit code 1 and no panic for a missing device; with `--python` also import,
`list_power_supplies()` and a catchable `Exception` for a missing device.

```bash
cargo build --release
python scripts/smoke_test.py --cli target/release/ka3005p --python      # Windows: ka3005p.exe
python scripts/smoke_test.py --cli target/release/psuctl                # the second name
python scripts/smoke_test.py --python                                   # only the installed module
```

**With hardware** — add `--device <port>` (e.g. `COM5`, `/dev/ttyACM0`; `ka3005p list` shows it).
This additionally reads the status, sets the voltage and current **setpoints** to test values,
reads them back and restores the originals. **The output must be off**: the test refuses to
run (exit code 2) if it is on, and never switches it on. Still, disconnect any load first.

```bash
python scripts/smoke_test.py --cli target/release/ka3005p --python --device /dev/ttyACM0
```

The last line says whether hardware was tested: `hardware: RUN on <port>` or
`hardware: NOT RUN`. Exit code 0 = all passed, 1 = a check failed, 2 = usage or precondition.

## Continuous integration
`.github/workflows/ci.yml` runs on pushes to `master`/`main`/`dev`, on pull requests and on demand
(Actions tab, *Run workflow*):

1. **lint** — `cargo fmt --check`, `cargo clippy -D warnings` (whole workspace, and with the Python
   module), unit tests of the scripts.
   **notices** — Legattice checks that `foss/THIRD-PARTY-NOTICES.md` is current and was made from
   this `Cargo.lock` (see *Third-party licences* below), checks every licence against the policy
   and runs `cargo audit`; on a tag any of these failing stops the run.
2. **build + smoke test** — on native GitHub-hosted runners, each with unit tests, release CLI,
   Python wheel (with the third-party notices inside), wheel install and the smoke test
   **without hardware** (on the three x64 runners also on Python 3.8, the oldest supported):

   | | x64 (AMD64) | arm64 |
   | :--- | :--- | :--- |
   | Linux | `ubuntu-22.04` | `ubuntu-22.04-arm` |
   | Windows | `windows-latest` | `windows-11-arm` |
   | macOS | `macos-15-intel` | `macos-15` (Apple Silicon) |

3. **macOS universal** — combines both macOS CLI builds with `lipo` into one binary for
   x64 + arm64 and smoke-tests it.
   **msix-bundle** — each Windows build also makes the Microsoft Store package (MSIX) of its
   architecture with Legattice's `msix` command (manifest `packaging/msix/Package.appxmanifest`,
   settings `msix` in `foss/notices-config.json`, the third-party notices always inside; packed,
   unpacked and checked); this job combines both into `psuctl_<version>.msixbundle`, artifact
   `psuctl-msixbundle` (kept 30 days). It is uploaded to Partner Center by hand; unsigned, it is
   not on the GitHub release (the Store signs it). After a Store install, `psuctl` is a command in
   every terminal; the Start menu entry runs `psuctl-start.exe` (`packaging/msix/psuctl-start/`,
   only in the package), which opens a Command Prompt with psuctl ready and keeps it open.
4. **package** — `scripts/make_release_page.py` gives the files user-facing names
   (`psuctl-<version>-windows-x64.exe`, `…-macos-universal`, …), writes `SHA256SUMS.txt`
   and **`DOWNLOADS.md`**: one page with a "which file do I need" table and install / usage
   instructions. The page is shown on the run's summary page, and everything is uploaded as
   one artifact `release-all-platforms` (kept 14 days).
5. **sdist** — the Python source package, built, installed (compiles it) and smoke-tested.
6. **crate-dropin** — `cargo publish --dry-run`, then `dropin-test/`, a program written for
   upstream `ka3005p` 0.7.0, runs unchanged against upstream and against the packaged `psuctl`.

**Releasing:** push a tag. Any tag makes a GitHub Release with all files and `DOWNLOADS.md`
as its text, once every build and test above passed. Only the tag **`v<version>`** (the version
in `Cargo.toml`) also publishes the packages, in this order, each followed by a test of what was
published — the rehearsal on TestPyPI first, so nothing permanent is published before it passed:

| Job | Publishes / tests | Waits for |
| :--- | :--- | :--- |
| testpypi-publish | wheels + sdist on TestPyPI (rehearsal) | — |
| testpypi-install | `pip install psuctl` (wheel only) from TestPyPI + smoke test, 8 runners, Python 3.8 and newest | — |
| crate-publish | `psuctl` on crates.io | approval (environment `crates-io`) |
| crate-verify | `dropin-test/` against `psuctl` from crates.io | — |
| pypi-publish | wheels + sdist on PyPI | approval (environment `pypi`) |
| pypi-install | the same pip test from PyPI | — |

If a job fails after a publish, use *Re-run failed jobs* (never *Re-run all jobs*); an upload to
TestPyPI or PyPI that stopped halfway is completed by the re-run. A running tag run is never
cancelled by a newer push.

```bash
git tag v0.7.53 && git push origin v0.7.53
```

A version on crates.io or PyPI can never be replaced: a mistake needs a new version.

**One-time setup** (repository owner, on the websites; no token is ever written into the repo):
- GitHub, *Settings → Environments*: create `crates-io` and `pypi` with yourself as
  *required reviewer*, and `testpypi` without — **before the first tag**: GitHub creates a missing
  environment by itself, without any approval rule, when a job names it.
- crates.io: *Trusted Publishing* (crate settings on crates.io → *Trusted Publishing*):
  owner `blessia-blessini`, repository `psuctl`, workflow `ci.yml`, environment `crates-io`.
  No token is stored anywhere (0.7.51, the first version, still needed one; it is deleted).
  To check it without publishing: *Run workflow* with *check_crates_io_trust* ticked, or
  `gh workflow run ci.yml --repo blessia-blessini/psuctl --ref dev -f check_crates_io_trust=true`,
  then approve the environment `crates-io`; the job *check crates.io trusted publishing* must pass.
- pypi.org and test.pypi.org: add a *pending trusted publisher* for project `psuctl`,
  this repository, workflow `ci.yml`, environment `pypi` (resp. `testpypi`).

The arm64 Linux and Windows runners are free for public repositories only.

## Third-party licences (FOSS scan)

psuctl's binaries and wheels contain about 100 open-source libraries; their licences ask that
their notices go with every copy. These come from a scan, never written by hand:

1. **Scan** — Actions → *FOSS scan* → *Run workflow* (`.github/workflows/foss-scan.yml`). It runs
   [Legattice](https://github.com/blessia-blessini/legattice) (ORT + ScanCode) on the chosen
   branch: every licence and copyright in psuctl and its dependencies. Earlier results are
   reused, so a scan after small changes takes minutes. *block on undecided topics*:
   `low` makes the run fail while any finding is undecided.
2. **Decide** — findings a tool cannot settle (an unclear licence, a copyleft, text that only
   looks like a licence) become *open topics*. The maintainer decides each one in a **private**
   ledger repository (the scan reads it with a read-only deploy key, secrets
   `LEGATTICE_LEDGER_REPOSITORY` and `LEGATTICE_LEDGER_KEY`); the public outputs carry the
   outcome, never the reasons or who decided.
3. **Notices** — Legattice's `notices` command writes them from the scanned `Cargo.lock`, the
   settings `foss/notices-config.json` (product, licence, build targets) and the decisions.
   Only declared or decided licences enter, never what the scan merely detected; a copyleft
   library (serialport: MPL-2.0) gets its full licence text and the link to the source of
   exactly the version shipped.
4. **Pull request** — when the results differ from `foss/` on `dev`, Legattice's
   `notices-pull-request` opens a pull request into `dev` with only these files changed. If
   GitHub refuses it (*Allow GitHub Actions to create and approve pull requests* not set), the
   run's summary gives the `gh` commands to open it by hand:

   | File | What |
   | :--- | :--- |
   | `foss/THIRD-PARTY-NOTICES.md` | every library with its licence, copyright and licence text; goes into each wheel and the release |
   | `foss/notices.json` | the same as data |
   | `foss/notice-additions.json` | licences the decisions add beyond what packages declare, and which `Cargo.lock` was scanned |

5. **Release** — CI uses the notices only if `foss/notice-additions.json` names the `Cargo.lock`
   being built: after a dependency change, scan again and merge the pull request before tagging.
   The release gets one SBOM (CycloneDX) per build target, made by Legattice `release-files`
   (`psuctl_<version>_sbom.zip`); none is committed.

## Known working power supplies
If this tool works for you please add your device to this list:
 * Korad KA3005P
 * Korad KD3005P
 * Tenma 72-2540
 * RS PRO RS6005p

## Interactive Mode
Using the interactive mode you can send continues stream of commands to the power supply.
This can be used e.g. to apply an automated voltage ramp.

```bash
> python3 ramp.py -f 10 -t 20 -p 10 | ka3005p interactive
```
`ka3005p`: `psuctl` in future versions, old command name kept for drop-in replacement in
versions before 0.8.0 (`psuctl interactive` works the same today).

For more details check out the `ramp.py` script in `scripts/ramp.py`.

# License
Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](https://github.com/blessia-blessini/psuctl/blob/dev/LICENSE-APACHE) or
  https://www.apache.org/licenses/LICENSE-2.0)

- MIT license ([LICENSE](https://github.com/blessia-blessini/psuctl/blob/dev/LICENSE) or https://opensource.org/licenses/MIT)

at your option.

Contributing: pull requests need the [Contributor Licence Agreement](https://github.com/blessia-blessini/psuctl/blob/dev/CLA.md) (one comment on your
first pull request). Privacy: psuctl collects no data at all, see [PRIVACY.md](https://github.com/blessia-blessini/psuctl/blob/dev/PRIVACY.md).
