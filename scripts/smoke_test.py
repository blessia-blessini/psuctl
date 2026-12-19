#!/usr/bin/env python3
# LEGAL NOTE:
# Copyright (C) 2026 Blessia Blessini, owner of blessini.com
# email: blessia AT blessini.com
#
# SPDX-License-Identifier: MIT OR Apache-2.0
# This program is licenced under your choice of either
#   the MIT License (file LICENSE), or
#   the Apache License, Version 2.0 (file LICENSE-APACHE,
#     https://www.apache.org/licenses/LICENSE-2.0)
# Both licence files are in the root folder of the repository.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.
# END OF NOTE

"""Elementary smoke tests for the CLI psuctl and, optionally, the Python module.

Two modes:

* Without hardware (default; this is what CI runs): the CLI starts, reports the
  version from Cargo.toml, lists its subcommands, lists serial ports, rejects bad
  usage with exit code 2 and reports a missing device with exit code 1 - without
  a panic. With --python, the installed module imports, lists power supplies and
  raises a PsuError (an Exception) for a missing device.

* With hardware (--device PORT): additionally reads the status of the supply on
  PORT, changes the voltage and current *setpoints* and restores them. The
  output must be OFF before the test starts and stays OFF throughout; the test
  refuses to run otherwise. Nothing is switched on.

Exit codes: 0 = all checks passed, 1 = a check failed,
            2 = usage error or a precondition is not met (e.g. output is ON).

Only the Python standard library is used (Python >= 3.8).

Examples:
    python scripts/smoke_test.py --cli target/release/psuctl
    python scripts/smoke_test.py --cli target/release/psuctl.exe --python
    python scripts/smoke_test.py --cli target/release/psuctl.exe --python --device COM5
    python scripts/smoke_test.py --python      # only the installed module (pip install psuctl)
"""

import argparse
import os
import re
import subprocess
import sys
import tempfile
import time
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent

SUBCOMMANDS = ("power", "status", "idn", "measure", "voltage", "current", "save", "load",
               "ocp", "ovp", "beep", "list", "interactive")

# A port name that cannot exist, so opening it must fail cleanly.
MISSING_PORT = "PSUCTL-NO-SUCH-PORT" if os.name == "nt" else "/dev/psuctl-no-such-port"

# Markers of a Rust panic (plain, and as reported by the human_panic crate).
PANIC_MARKERS = ("panicked", "Well, this is embarrassing")

# Status line as printed by `impl Display for Status` in src/lib.rs, e.g.
# "Voltage:  0.00 ( 2.55), Current: 0.000 (2.000), CH1: OutputOFF, Beep: On, Output: Off, OCP: Off, OVP: Off"
STATUS_RE = re.compile(
    r"Voltage:\s*(?P<v>[\d.]+)\s*\(\s*(?P<v_set>[\d.]+)\),\s*"
    r"Current:\s*(?P<i>[\d.]+)\s*\(\s*(?P<i_set>[\d.]+)\).*"
    r"Output:\s*(?P<output>On|Off)"
)

# Setpoint round trip: two candidates each, so the test value always differs
# from the original setpoint. Tolerances follow the PSU's resolution
# (10 mV, 1 mA) plus one step.
VOLTAGE_CANDIDATES = (1.23, 2.34)
CURRENT_CANDIDATES = (0.123, 0.234)
VOLTAGE_TOL = 0.011
CURRENT_TOL = 0.0011
SETTLE_S = 0.2  # pause between a set command and the read-back


class PreconditionError(Exception):
    """The hardware is not in a state the test may touch (exit code 2)."""


#**************************************************************
# Runner
#**************************************************************
class Runner:
    """Runs named checks, prints one PASS/FAIL line each, keeps the tally."""

    def __init__(self):
        self.passed = 0
        self.failed = 0

    def check(self, name, func):
        try:
            detail = func()
        except AssertionError as err:
            self.failed += 1
            print(f"FAIL  {name}: {err}")
            return
        self.passed += 1
        print(f"PASS  {name}" + (f": {detail}" if detail else ""))
# Runner END ***************************************************


#**************************************************************
# run_cli
#**************************************************************
def run_cli(cli, *args, timeout=30):
    """Run the CLI with args; return (exit code, stdout, stderr)."""
    proc = subprocess.run([str(cli), *args], capture_output=True, text=True, timeout=timeout)
    return proc.returncode, proc.stdout, proc.stderr
# run_cli END **************************************************


#**************************************************************
# run_python
#**************************************************************
def run_python(code, *args):
    """Run code in a fresh interpreter, outside the repository.

    The working directory is a temp dir, so `import psuctl` resolves to the
    installed module and never to the source folder python/psuctl.
    """
    with tempfile.TemporaryDirectory() as tmp:
        proc = subprocess.run([sys.executable, "-c", code, *args], capture_output=True,
                              text=True, cwd=tmp, timeout=60)
    return proc.returncode, proc.stdout, proc.stderr
# run_python END ***********************************************


#**************************************************************
# assert_no_panic
#**************************************************************
def assert_no_panic(*outputs):
    for text in outputs:
        for marker in PANIC_MARKERS:
            assert marker not in text, f"panic marker {marker!r} in output: {text.strip()!r}"
# assert_no_panic END ******************************************


#**************************************************************
# cargo_version
#**************************************************************
def cargo_version():
    """The package version from Cargo.toml (first `version = "..."` line)."""
    text = (REPO_ROOT / "Cargo.toml").read_text(encoding="utf-8")
    match = re.search(r'^version\s*=\s*"([^"]+)"', text, re.MULTILINE)
    if not match:
        raise SystemExit("smoke_test: no version found in Cargo.toml")
    return match.group(1)
# cargo_version END ********************************************


# The name the CLI shows in --version, whatever the file is called (src/bin/psuctl.rs).
COMMAND_NAME = "psuctl"


#**************************************************************
# parse_status
#**************************************************************
def parse_status(text):
    """Parse a status line into floats and the output state; assert on mismatch."""
    match = STATUS_RE.search(text)
    assert match, f"status line not recognised: {text.strip()!r}"
    return {
        "v": float(match["v"]), "v_set": float(match["v_set"]),
        "i": float(match["i"]), "i_set": float(match["i_set"]),
        "output": match["output"],
    }
# parse_status END *********************************************


#**************************************************************
# no_hw_cli_checks
#**************************************************************
def no_hw_cli_checks(runner, cli):
    """CLI checks that need no power supply."""
    state = {}

    def version():
        code, out, err = run_cli(cli, "--version")
        assert code == 0, f"exit {code}, stderr {err.strip()!r}"
        expected = f"{COMMAND_NAME} {cargo_version()}"
        assert out.strip() == expected, f"got {out.strip()!r}, expected {expected!r}"
        return out.strip()

    def help_lists_subcommands():
        code, out, err = run_cli(cli, "--help")
        assert code == 0, f"exit {code}, stderr {err.strip()!r}"
        missing = [c for c in SUBCOMMANDS if not re.search(rf"^\s+{c}\s", out, re.MULTILINE)]
        assert not missing, f"subcommands missing from --help: {missing}"

    def list_detected():
        code, out, err = run_cli(cli, "list")
        assert code == 0, f"exit {code}, stderr {err.strip()!r}"
        text = out.strip()
        assert text.startswith("[") and text.endswith("]"), f"not a list: {text!r}"
        state["detected_empty"] = text == "[]"
        return "none detected" if state["detected_empty"] else text.replace("\n", " ")

    def list_all_ports():
        code, out, err = run_cli(cli, "list", "--verbose")
        assert code == 0, f"exit {code}, stderr {err.strip()!r}"

    def bad_usage():
        code, out, err = run_cli(cli, "no-such-command")
        assert code == 2, f"exit {code}, expected 2 (usage error)"
        assert_no_panic(out, err)
        code, out, err = run_cli(cli, "voltage")  # missing argument
        assert code == 2, f"'voltage' without value: exit {code}, expected 2"

    def missing_port():
        code, out, err = run_cli(cli, "--device", MISSING_PORT, "status")
        assert code == 1, f"exit {code}, expected 1"
        assert "Error" in err, f"no error message on stderr: {err.strip()!r}"
        assert_no_panic(out, err)
        return err.strip()

    def no_supply_autodetect():
        code, out, err = run_cli(cli, "status")
        assert code == 1, f"exit {code}, expected 1"
        assert "No Power Supply Found" in err, f"stderr {err.strip()!r}"
        assert_no_panic(out, err)

    runner.check("cli --version matches Cargo.toml", version)
    runner.check("cli --help lists all subcommands", help_lists_subcommands)
    runner.check("cli list (detected supplies)", list_detected)
    runner.check("cli list --verbose (all serial ports)", list_all_ports)
    runner.check("cli rejects bad usage with exit 2", bad_usage)
    runner.check("cli missing port: exit 1, message, no panic", missing_port)
    if state.get("detected_empty"):
        runner.check("cli status without supply: exit 1, no panic", no_supply_autodetect)
    else:
        print("SKIP  cli status without supply: a supply is detected")
    return state
# no_hw_cli_checks END *****************************************


#**************************************************************
# no_hw_python_checks
#**************************************************************
def no_hw_python_checks(runner, detected_empty=None):
    """Python module checks that need no power supply. detected_empty: from the
    CLI's list; None (no --cli) takes it from list_power_supplies()."""
    state = {"detected_empty": detected_empty}

    def distribution_version():
        code, out, err = run_python(
            "import importlib.metadata as m; print(m.version('psuctl'))")
        assert code == 0, f"distribution psuctl not installed: {err.strip()}"
        assert out.strip() == cargo_version(),             f"installed psuctl {out.strip()}, Cargo.toml {cargo_version()}"
        return f"psuctl {out.strip()}"

    def imports():
        code, out, err = run_python(
            "import os, psuctl; print(os.path.dirname(psuctl.__file__))")
        assert code == 0, f"import failed: {err.strip()}"
        return f"from {out.strip()}"

    def old_import_name():
        # Scripts written for 0.7.x and for upstream say "from ka3005p import
        # PowerSupply": that still works, warns once, and gives the same class.
        code, out, err = run_python(
            "import warnings\n"
            "with warnings.catch_warnings(record=True) as seen:\n"
            "    warnings.simplefilter('always')\n"
            "    from ka3005p import PowerSupply\n"
            "import psuctl\n"
            "assert PowerSupply is psuctl.PowerSupply, 'not the same class'\n"
            "mine = [w for w in seen if 'psuctl' in str(w.message)]\n"
            "assert [w.category.__name__ for w in mine] == ['DeprecationWarning'], mine\n"
            "# The warning must point at the importing line (here: this -c text).\n"
            "assert mine[0].filename == '<string>', mine[0].filename\n")
        assert code == 0, err.strip()
        return "same class as psuctl.PowerSupply, DeprecationWarning"

    def stubs_match():
        # The type stubs (psuctl/__init__.pyi) must name exactly the public
        # names of the module, and the public members of each of its classes.
        code, out, err = run_python(
            "import ast, os, warnings, psuctl\n"
            "with warnings.catch_warnings():\n"
            "    warnings.simplefilter('ignore')\n"
            "    import ka3005p\n"
            "for package in (psuctl, ka3005p):\n"
            "    for name in ('py.typed', '__init__.pyi'):\n"
            "        path = os.path.join(os.path.dirname(package.__file__), name)\n"
            "        assert os.path.isfile(path), f'{package.__name__}/{name} is missing'\n"
            "folder = os.path.dirname(psuctl.__file__)\n"
            "with open(os.path.join(folder, '__init__.pyi'), encoding='utf-8') as stub_file:\n"
            "    tree = ast.parse(stub_file.read())\n"
            "classes = {n.name: n for n in tree.body if isinstance(n, ast.ClassDef)}\n"
            "assert set(classes) == set(psuctl.__all__), "
            "f'stubs: {sorted(classes)}; module: {sorted(psuctl.__all__)}'\n"
            "count = 0\n"
            "for name in ('PowerSupply', 'Mode'):\n"
            "    stub = set()\n"
            "    for node in classes[name].body:\n"
            "        if isinstance(node, ast.FunctionDef):\n"
            "            stub.add(node.name)\n"
            "        elif isinstance(node, ast.Assign):\n"
            "            stub.update(t.id for t in node.targets)\n"
            "        elif isinstance(node, ast.AnnAssign):\n"
            "            stub.add(node.target.id)\n"
            "    stub = {n for n in stub if not n.startswith('_')}\n"
            "    real = {n for n in dir(getattr(psuctl, name)) if not n.startswith('_')}\n"
            "    assert stub == real, f'{name}: only in the stubs: {sorted(stub - real)}; "
            "only in the module: {sorted(real - stub)}'\n"
            "    count += len(real)\n"
            "print(count)\n")
        assert code == 0, err.strip()
        return f"{out.strip()} public members"

    def error_and_mode_types():
        # PsuError must stay an Exception (code written for 0.8.1 and older
        # catches "Exception"); the two modes compare by value.
        code, out, err = run_python(
            "from psuctl import Mode, PsuError\n"
            "assert issubclass(PsuError, Exception), PsuError.__mro__\n"
            "assert Mode.CC == Mode.CC and Mode.CC != Mode.CV\n"
            "# A Mode is no number, and it can be a key or a member of a set.\n"
            "assert Mode.CC != 0 and Mode.CV != 1\n"
            "assert len({Mode.CC, Mode.CV, Mode.OUTPUT_OFF, Mode.CC}) == 3\n"
            "print(PsuError.__module__, repr(Mode.CC), repr(Mode.CV))\n")
        assert code == 0, err.strip()
        return out.strip()

    def lists():
        code, out, err = run_python(
            "from psuctl import PowerSupply\n"
            "devs = PowerSupply.list_power_supplies()\n"
            "assert isinstance(devs, list), type(devs)\n"
            "print(devs)")
        assert code == 0, err.strip()
        if state["detected_empty"] is None:
            state["detected_empty"] = out.strip() == "[]"
        return out.strip()

    def missing_port_raises_exception():
        code, out, err = run_python(
            "import sys\n"
            "from psuctl import PowerSupply, PsuError\n"
            "try:\n"
            "    PowerSupply(sys.argv[1])\n"
            "except Exception as e:\n"
            "    assert type(e) is PsuError, type(e)\n"
            "    assert str(e), 'no error text'\n"
            "    print(type(e).__name__)\n"
            "else:\n"
            "    sys.exit('no exception for a missing port')\n", MISSING_PORT)
        assert code == 0, err.strip()
        assert_no_panic(out, err)
        return f"raised {out.strip()}, caught as Exception"

    def no_supply_raises_exception():
        code, out, err = run_python(
            "import sys\n"
            "from psuctl import PowerSupply, PsuError\n"
            "try:\n"
            "    PowerSupply()\n"
            "except Exception as e:\n"
            "    assert type(e) is PsuError, type(e)\n"
            "    print(type(e).__name__)\n"
            "else:\n"
            "    sys.exit('no exception without a supply')\n")
        assert code == 0, err.strip()
        assert_no_panic(out, err)
        return f"raised {out.strip()}, caught as Exception"

    runner.check("python: installed psuctl has the Cargo.toml version", distribution_version)
    runner.check("python: import psuctl (installed module)", imports)
    runner.check("python: the old import name ka3005p still works", old_import_name)
    runner.check("python: the type stubs name the members of the module", stubs_match)
    runner.check("python: list_power_supplies() returns a list", lists)
    runner.check("python: PsuError is an Exception; Mode compares and hashes by value", error_and_mode_types)
    runner.check("python: missing port raises PsuError, catchable as Exception",
                 missing_port_raises_exception)
    if state["detected_empty"]:
        runner.check("python: PowerSupply() without supply raises PsuError",
                     no_supply_raises_exception)
    else:
        print("SKIP  python: PowerSupply() without supply: a supply is detected")
# no_hw_python_checks END **************************************


#**************************************************************
# hw_status
#**************************************************************
def hw_status(cli, device):
    code, out, err = run_cli(cli, "--device", device, "status")
    assert code == 0, f"status on {device}: exit {code}, stderr {err.strip()!r}"
    return parse_status(out)
# hw_status END ************************************************


#**************************************************************
# hw_set
#**************************************************************
def hw_set(cli, device, command, value):
    code, _out, err = run_cli(cli, "--device", device, command, f"{value}")
    assert code == 0, f"{command} {value} on {device}: exit {code}, stderr {err.strip()!r}"
# hw_set END ***************************************************


#**************************************************************
# run_all
#**************************************************************
def run_all(*actions):
    """Call every action, even when an earlier one raises; then re-raise the
    first error. Used to restore both setpoints when one restore fails."""
    first_error = None
    for action in actions:
        try:
            action()
        except BaseException as err:  # also Ctrl+C: the other restores still run
            if first_error is None:
                first_error = err
    if first_error is not None:
        raise first_error
# run_all END **************************************************


#**************************************************************
# hw_checks
#**************************************************************
def hw_checks(runner, cli, device, with_python):
    """Checks on a real supply. Touches setpoints only; the output stays off."""

    def port_listed():
        code, out, err = run_cli(cli, "list", "--verbose")
        assert code == 0, f"exit {code}, stderr {err.strip()!r}"
        assert device.lower() in out.lower(), f"{device} not among serial ports"

    runner.check(f"hw: {device} is a serial port", port_listed)

    # Guard: never touch a supply whose output is on - a load may be connected.
    try:
        start = hw_status(cli, device)
    except AssertionError as err:
        runner.failed += 1
        print(f"FAIL  hw: read status: {err}")
        return
    print(f"PASS  hw: read status: setpoints {start['v_set']:.2f} V / "
          f"{start['i_set']:.3f} A, output {start['output']}")
    runner.passed += 1
    if start["output"] != "Off":
        raise PreconditionError(f"output of {device} is ON - switch it off; the hardware "
                                "smoke test only runs with the output off")

    v_test = next(v for v in VOLTAGE_CANDIDATES if abs(v - start["v_set"]) > VOLTAGE_TOL)
    i_test = next(i for i in CURRENT_CANDIDATES if abs(i - start["i_set"]) > CURRENT_TOL)

    def setpoint_round_trip():
        try:
            hw_set(cli, device, "voltage", v_test)
            hw_set(cli, device, "current", i_test)
            time.sleep(SETTLE_S)
            now = hw_status(cli, device)
            assert abs(now["v_set"] - v_test) <= VOLTAGE_TOL, \
                f"voltage setpoint {now['v_set']}, expected {v_test}"
            assert abs(now["i_set"] - i_test) <= CURRENT_TOL, \
                f"current setpoint {now['i_set']}, expected {i_test}"
            assert now["output"] == "Off", "output switched on during the test"
        finally:
            run_all(lambda: hw_set(cli, device, "voltage", start["v_set"]),
                    lambda: hw_set(cli, device, "current", start["i_set"]))
        return f"set {v_test} V / {i_test} A, read back"

    def setpoints_restored():
        time.sleep(SETTLE_S)
        now = hw_status(cli, device)
        assert abs(now["v_set"] - start["v_set"]) <= VOLTAGE_TOL, \
            f"voltage setpoint {now['v_set']}, expected {start['v_set']}"
        assert abs(now["i_set"] - start["i_set"]) <= CURRENT_TOL, \
            f"current setpoint {now['i_set']}, expected {start['i_set']}"
        assert now["output"] == "Off", "output is on"

    def python_finds_the_supply():
        # Without a parameter the first supply found is opened. One handle at a
        # time: the object is deleted before the checks below open the port again.
        code, out, err = run_python(
            "from psuctl import PowerSupply\n"
            "ps = PowerSupply()\n"
            "assert ps.is_off(), 'output is on'\n"
            "del ps\n")
        assert code == 0, err.strip()

    def python_reads():
        code, out, err = run_python(
            "import sys\n"
            "from psuctl import PowerSupply\n"
            "ps = PowerSupply(sys.argv[1])\n"
            "print(ps.status)\n"
            "assert isinstance(ps.voltage, float)\n", device)
        assert code == 0, err.strip()
        assert parse_status(out)["output"] == "Off", "output is on"
        # The output is off, so the mode is OutputOFF; the line of 0.8.1 and older had Lock.
        assert "CH1: OutputOFF," in out and "OCP: " in out and "OVP: " in out, out.strip()
        assert "Lock" not in out, out.strip()

    def identifies():
        code, out, err = run_cli(cli, "-d", device, "idn")
        assert code == 0, f"exit {code}, stderr {err.strip()!r}"
        lines = out.splitlines()
        assert len(lines) == 1 and lines[0].strip(), f"expected one line, got {len(lines)}"
        # The answer holds the serial number: show only what stands before it.
        return lines[0].split(" SN:")[0]

    def measures():
        shown = []
        for quantity, digits in (("voltage", 2), ("current", 3)):
            code, out, err = run_cli(cli, "-d", device, "measure", quantity)
            assert code == 0, f"measure {quantity}: exit {code}, stderr {err.strip()!r}"
            assert re.fullmatch(rf"\d+\.\d{{{digits}}}", out.strip()), \
                f"measure {quantity}: not a plain number: {out!r}"
            shown.append(out.strip())
        return f"{shown[0]} V, {shown[1]} A"

    def bad_memory_refused():
        for command in ("save", "load"):
            for memory in ("0", "6"):
                code, out, err = run_cli(cli, "-d", device, command, memory)
                assert code == 1, f"{command} {memory}: exit {code}"
                assert "must be 1 to 5" in err, f"{command} {memory}: {err.strip()!r}"
                assert_no_panic(out, err)

    def python_single_values():
        code, out, err = run_python(
            "import sys\n"
            "from psuctl import Mode, PowerSupply, PsuError\n"
            "ps = PowerSupply(sys.argv[1])\n"
            "assert isinstance(ps.idn, str) and ps.idn, 'idn'\n"
            "assert ps.mode == Mode.OUTPUT_OFF, f'mode {ps.mode} with the output off'\n"
            "# Each protection: switch it both ways, read it back, restore it.\n"
            "for name in ('ocp', 'ovp'):\n"
            "    before = getattr(ps, name)\n"
            "    assert isinstance(before, bool), name\n"
            "    try:\n"
            "        for wanted in (not before, before):\n"
            "            setattr(ps, name, wanted)\n"
            "            assert getattr(ps, name) is wanted, f'{name} = {wanted} not read back'\n"
            "    finally:\n"
            "        setattr(ps, name, before)\n"
            "assert isinstance(ps.measured_voltage, float), 'measured_voltage'\n"
            "assert isinstance(ps.measured_current, float), 'measured_current'\n"
            "assert isinstance(ps.current, float), 'current'\n"
            "assert isinstance(ps.beep, bool), 'beep'\n"
            "assert ps.is_off() and not ps.is_on(), 'output state'\n"
            "for call in (ps.save, ps.load):\n"
            "    try:\n"
            "        call(6)\n"
            "    except PsuError as e:\n"
            "        assert 'must be 1 to 5' in str(e), str(e)\n"
            "    else:\n"
            "        sys.exit('memory 6 was accepted')\n", device)
        assert code == 0, err.strip()

    runner.check("hw: setpoint round trip (output off)", setpoint_round_trip)
    runner.check("hw: setpoints restored, output still off", setpoints_restored)
    runner.check("hw: idn prints one line", identifies)
    runner.check("hw: measure voltage / current print a plain number", measures)
    runner.check("hw: save / load refuse a memory outside 1 to 5", bad_memory_refused)
    if with_python:
        runner.check("hw python: PowerSupply() without a parameter opens the supply",
                     python_finds_the_supply)
        runner.check("hw python: PowerSupply(port).status and .voltage", python_reads)
        runner.check("hw python: idn, measured values, mode, ocp / ovp, flags, memory check", python_single_values)
# hw_checks END ************************************************


#**************************************************************
# absolute_cli
#**************************************************************
def absolute_cli(path):
    """The CLI path made absolute.

    Path("./psuctl") becomes the bare name "psuctl", and on Linux/macOS
    subprocess looks a bare name up on PATH only, never in the current folder
    (Windows does search it) - so a file that is_file() sees is "not found".
    """
    return Path(path).resolve()
# absolute_cli END *********************************************


#**************************************************************
# main
#**************************************************************
def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--cli", type=Path,
                        help="path to the psuctl executable")
    parser.add_argument("--python", action="store_true",
                        help="also check the installed Python module (this interpreter)")
    parser.add_argument("--device", metavar="PORT",
                        help="serial port of a connected supply (e.g. COM5, /dev/ttyACM0); "
                             "enables the hardware checks")
    args = parser.parse_args(argv)

    if not args.cli and not args.python:
        parser.error("give --cli, --python or both")
    if args.device and not args.cli:
        parser.error("--device needs --cli")
    if args.cli and not args.cli.is_file():
        print(f"smoke_test: CLI not found: {args.cli}", file=sys.stderr)
        return 2

    runner = Runner()
    detected_empty = None
    if args.cli:
        args.cli = absolute_cli(args.cli)
        detected_empty = no_hw_cli_checks(runner, args.cli).get("detected_empty", False)
    if args.python:
        no_hw_python_checks(runner, detected_empty)

    hardware = "NOT RUN (no --device given)"
    if args.device:
        try:
            hw_checks(runner, args.cli, args.device, args.python)
        except PreconditionError as err:
            print(f"STOP  {err}", file=sys.stderr)
            return 2
        hardware = f"RUN on {args.device}"

    print(f"\n{runner.passed} passed, {runner.failed} failed; hardware: {hardware}")
    return 1 if runner.failed else 0
# main END *****************************************************


if __name__ == "__main__":
    sys.exit(main())
