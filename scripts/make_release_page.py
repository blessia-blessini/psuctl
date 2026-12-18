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

"""Collect the CI build outputs into one release folder with a download page.

Reads the merged CI artifacts (CLI binaries named psuctl-<target-triple>[.exe],
the universal macOS binary and the Python wheels), and writes to --out:

* the CLI binaries under user-facing names: psuctl-<version>-<platform>[.exe]
* the wheels, unchanged (pip needs the original wheel file name)
* SHA256SUMS.txt
* DOWNLOADS.md - one page: which file to download, how to install, how to use.
  CI shows it on the run page and uses it as the GitHub Release text.

Stops with exit code 1 if an expected file is missing, so an incomplete set is
never published.

Only the Python standard library is used (Python >= 3.8).

Example:
    python scripts/make_release_page.py --in in --out release --version 0.7.0 \
        --repo owner/psuctl --tag 0.7.0
"""

import argparse
import hashlib
import re
import shutil
import sys
from pathlib import Path

#**************************************************************
# PLATFORMS - one row of the download table each
#**************************************************************
# key: used by the install instructions; cli_source: file name as produced by ci.yml; cli_asset: user-facing name
# ({v} = version); wheel_tags: wheel platform-tag regexes for this row.
PLATFORMS = (
    {
        "key": "windows-x64",
        "label": "Windows, x64",
        "hint": "most Windows PCs (Intel / AMD)",
        "cli_source": "psuctl-x86_64-pc-windows-msvc.exe",
        "cli_asset": "psuctl-{v}-windows-x64.exe",
        "wheel_tags": (r"^win_amd64$",),
    },
    {
        "key": "windows-arm64",
        "label": "Windows, arm64",
        "hint": "Windows on ARM, e.g. Snapdragon laptops",
        "cli_source": "psuctl-aarch64-pc-windows-msvc.exe",
        "cli_asset": "psuctl-{v}-windows-arm64.exe",
        "wheel_tags": (r"^win_arm64$",),
    },
    {
        "key": "macos",
        "label": "macOS, Apple Silicon and Intel",
        "hint": "one universal binary for every Mac",
        "cli_source": "psuctl-universal-apple-darwin",
        "cli_asset": "psuctl-{v}-macos-universal",
        "wheel_tags": (r"^macosx_.*_arm64$", r"^macosx_.*_x86_64$"),
    },
    {
        "key": "linux-x64",
        "label": "Linux, x64",
        "hint": "PCs and servers (`uname -m` says `x86_64`)",
        "cli_source": "psuctl-x86_64-unknown-linux-gnu",
        "cli_asset": "psuctl-{v}-linux-x64",
        "wheel_tags": (r"^(many)?linux.*_x86_64$",),
    },
    {
        "key": "linux-arm64",
        "label": "Linux, arm64",
        "hint": "e.g. Raspberry Pi 4/5 with 64-bit OS (`uname -m` says `aarch64`)",
        "cli_source": "psuctl-aarch64-unknown-linux-gnu",
        "cli_asset": "psuctl-{v}-linux-arm64",
        "wheel_tags": (r"^(many)?linux.*_aarch64$",),
    },
)
# PLATFORMS END ************************************************

CHECKSUM_FILE = "SHA256SUMS.txt"
PAGE_FILE = "DOWNLOADS.md"
# Third-party licences, from the FOSS scan (ci.yml job "notices"); same name in the wheels
NOTICES_FILE = "THIRD-PARTY-NOTICES.md"
# Linux CLI and wheels are built on ubuntu-22.04 (ci.yml) and need only glibc
LINUX_NEEDS = "glibc 2.35 or newer: Ubuntu 22.04, Debian 12 or newer"


#**************************************************************
# wheel_tags
#**************************************************************
def wheel_tags(filename):
    """(python tag, abi tag, platform tag) of a wheel file name,
    e.g. ('cp38', 'abi3', 'win_amd64').

    Wheel names are {dist}-{version}(-{build})?-{python}-{abi}-{platform}.whl;
    a platform tag may hold several tags joined by '.'.
    """
    parts = filename[:-len(".whl")].split("-")
    if not filename.endswith(".whl") or len(parts) < 5:
        raise ValueError(f"not a wheel file name: {filename}")
    return parts[-3], parts[-2], parts[-1]
# wheel_tags END ***********************************************


#**************************************************************
# python_label
#**************************************************************
def python_label(python_tag, abi_tag=""):
    """'cp312' -> 'Python 3.12'; with abi tag 'abi3': 'Python 3.8 or newer'.
    Anything else is shown unchanged."""
    match = re.fullmatch(r"cp3(\d+)", python_tag)
    if not match:
        return python_tag
    return f"Python 3.{match.group(1)}" + (" or newer" if abi_tag == "abi3" else "")
# python_label END *********************************************


#**************************************************************
# sha256
#**************************************************************
def sha256(path):
    digest = hashlib.sha256()
    with open(path, "rb") as stream:
        for block in iter(lambda: stream.read(1 << 16), b""):
            digest.update(block)
    return digest.hexdigest()
# sha256 END ***************************************************


#**************************************************************
# collect
#**************************************************************
def collect(in_dir, out_dir, version):
    """Copy the expected files from in_dir to out_dir.

    Returns one entry per PLATFORMS row: {"platform", "cli", "wheels"}.
    Raises FileNotFoundError naming every missing file.
    """
    all_wheels = sorted(p.name for p in in_dir.rglob("*.whl"))
    rows, missing = [], []
    for platform in PLATFORMS:
        matches = list(in_dir.rglob(platform["cli_source"]))
        if not matches:
            missing.append(platform["cli_source"])
        wheels = [w for w in all_wheels
                  if any(re.search(t, part)
                         for t in platform["wheel_tags"]
                         for part in wheel_tags(w)[2].split("."))]
        for tag in platform["wheel_tags"]:
            if not any(re.search(tag, part) for w in wheels for part in wheel_tags(w)[2].split(".")):
                missing.append(f"wheel matching {tag} ({platform['label']})")
        rows.append({"platform": platform, "cli_src": matches[0] if matches else None,
                     "cli": platform["cli_asset"].format(v=version), "wheels": wheels})
    if missing:
        raise FileNotFoundError("missing in " + str(in_dir) + ": " + ", ".join(missing))

    out_dir.mkdir(parents=True, exist_ok=True)
    for row in rows:
        shutil.copyfile(row.pop("cli_src"), out_dir / row["cli"])
        for wheel in row["wheels"]:
            shutil.copyfile(next(in_dir.rglob(wheel)), out_dir / wheel)
    return rows
# collect END **************************************************


#**************************************************************
# write_checksums
#**************************************************************
def write_checksums(out_dir, names):
    """Write SHA256SUMS.txt in `sha256sum` format; return {name: hash}."""
    sums = {name: sha256(out_dir / name) for name in sorted(names)}
    write_lf(out_dir / CHECKSUM_FILE, "".join(f"{h}  {n}\n" for n, h in sums.items()))
    return sums
# write_checksums END ******************************************


#**************************************************************
# write_lf
#**************************************************************
def write_lf(path, text):
    """Write UTF-8 with LF line ends on every OS (`sha256sum -c` rejects CRLF)."""
    with open(path, "w", encoding="utf-8", newline="\n") as stream:
        stream.write(text)
# write_lf END *************************************************


#**************************************************************
# render_page
#**************************************************************
def render_page(rows, version, repo, tag=None, notices=False, sbom=None):
    """The DOWNLOADS.md text. With a tag, file names link to the release assets;
    with notices, a section names the third-party licence file; with sbom (the
    file name of Legattice's SBOM zip), that section names it too."""

    def link(name):
        if tag:
            return f"[`{name}`](https://github.com/{repo}/releases/download/{tag}/{name})"
        return f"`{name}`"

    def wheel_cell(wheels):
        return "<br>".join(f"{link(w)} ({python_label(*wheel_tags(w)[:2])})" for w in wheels)

    py_versions = sorted({python_label(*wheel_tags(w)[:2]) for r in rows for w in r["wheels"]})
    table = "\n".join(
        f"| **{r['platform']['label']}**<br>{r['platform']['hint']} "
        f"| {link(r['cli'])} | {wheel_cell(r['wheels'])} |" for r in rows)
    cli = {r["platform"]["key"]: r["cli"] for r in rows}

    return f"""# psuctl {version} — downloads

Control a Korad KA3005P (and compatible Tenma, RS PRO, Velleman, Stamos) bench power supply
over its USB or RS232 serial port — from the command line (CLI) or from Python.

## 1. Which file do I need?

Most people need only the **CLI** for their system. Take the **Python wheel** only if you want to
control the supply from your own Python scripts.

| Your system | Command-line tool (CLI) | Python module (wheel) |
| :--- | :--- | :--- |
{table}

Not sure? **Windows:** Settings → System → About → *System type* (x64 or ARM).
**macOS:** any Mac works with the universal file. **Linux:** run `uname -m`.

The wheels work with **{", ".join(py_versions)}** (`python --version`).

**Coming from `ka3005p` or psuctl 0.7?** From 0.8.0 on the command is `psuctl` and the Python
module is imported as `psuctl` (`from psuctl import PowerSupply`): in your scripts, replace
`ka3005p` by `psuctl`. The commands and options are unchanged. Python scripts with
`from ka3005p import PowerSupply` also run as they are (uninstall the package `ka3005p` first).

## 2. Install and use the CLI

Connect the supply by USB (or RS232), then:

**Windows** (PowerShell, in the download folder):
```powershell
.\\{cli['windows-x64']} list            # shows the detected supply, e.g. ["COM5"]
.\\{cli['windows-x64']} status          # voltage, current, output on/off
```
Optional: rename it to `psuctl.exe` and move it to a folder on your `PATH`.
Windows 10/11 needs no driver; if the device shows as "unknown", install the Korad VCP driver.

**macOS** (Terminal, in the download folder):
```bash
chmod +x {cli['macos']}
xattr -d com.apple.quarantine {cli['macos']}   # the file is not notarized by Apple
./{cli['macos']} list
```

**Linux** (in the download folder; take the file for your `uname -m`):
```bash
chmod +x {cli['linux-x64']}
sudo usermod -aG dialout "$USER"     # serial port access; log out and in once
./{cli['linux-x64']} list
```
The Linux files need {LINUX_NEEDS}.

**Everyday commands** (same on every system; shown as `psuctl` - use your downloaded file name,
or rename the file; the supply is found automatically):
```bash
psuctl  status                 # read voltage, current and output state
psuctl  voltage 5.0            # set the voltage setpoint (volts)
psuctl  current 0.5            # set the current limit (amperes)
psuctl  power on               # switch the output on (and: power off)
psuctl  -d COM5 status         # pick a port by hand, e.g. with several supplies
psuctl  --help                 # all commands
```

## 3. Install and use the Python module

```bash
python -m pip install psuctl            # from PyPI
python -m pip install <the .whl file>   # or a wheel from this page
```
```python
from psuctl import PowerSupply

ps = PowerSupply()          # first supply found; or PowerSupply("COM5")
ps.voltage = 5.0
ps.current = 0.5
print(ps.status)
```
A `PowerSupply` object may be used only from the thread that created it.
The Linux wheels need {LINUX_NEEDS} as well.

## 4. Check the download (optional)

`{CHECKSUM_FILE}` lists the SHA-256 of every file.
Windows: `Get-FileHash <file>` · macOS: `shasum -a 256 <file>` · Linux: `sha256sum -c {CHECKSUM_FILE} --ignore-missing`
""" + (f"""
## 5. Third-party licences

psuctl contains open-source libraries. Their licences and copyright notices are in
{link(NOTICES_FILE)}; the Python wheels carry the same file.
""" + (f"""
The software bill of materials (SBOM, CycloneDX), one file per platform, is in {link(sbom)}.
""" if sbom else "") if notices else "")
# render_page END **********************************************


#**************************************************************
# main
#**************************************************************
def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--in", dest="in_dir", required=True, type=Path,
                        help="folder with the merged CI artifacts")
    parser.add_argument("--out", dest="out_dir", required=True, type=Path,
                        help="release folder to create")
    parser.add_argument("--version", required=True, help="package version, e.g. 0.7.0")
    parser.add_argument("--repo", required=True, help="GitHub owner/name, for the links")
    parser.add_argument("--tag", help="release tag; when given, file names become download links")
    parser.add_argument("--notices", type=Path,
                        help=f"third-party licence file to publish as {NOTICES_FILE}")
    parser.add_argument("--sbom", type=Path,
                        help="the SBOM zip Legattice's release-files wrote, published under its name (needs --notices)")
    args = parser.parse_args(argv)

    if args.notices and not args.notices.is_file():
        print(f"make_release_page: notices file not found: {args.notices}", file=sys.stderr)
        return 1
    if args.sbom and not (args.notices and args.sbom.is_file()):
        print(f"make_release_page: --sbom needs --notices and an existing file: {args.sbom}", file=sys.stderr)
        return 1

    try:
        rows = collect(args.in_dir, args.out_dir, args.version)
    except (FileNotFoundError, ValueError) as err:
        print(f"make_release_page: {err}", file=sys.stderr)
        return 1
    names = [r["cli"] for r in rows] + [w for r in rows for w in r["wheels"]]
    if args.notices:
        shutil.copyfile(args.notices, args.out_dir / NOTICES_FILE)
        names.append(NOTICES_FILE)
    if args.sbom:
        shutil.copyfile(args.sbom, args.out_dir / args.sbom.name)
        names.append(args.sbom.name)
    write_checksums(args.out_dir, names)
    page = render_page(rows, args.version, args.repo, args.tag, notices=bool(args.notices),
                       sbom=args.sbom.name if args.sbom else None)
    write_lf(args.out_dir / PAGE_FILE, page)
    print(f"make_release_page: {len(names)} files, {CHECKSUM_FILE} and {PAGE_FILE} in {args.out_dir}")
    return 0
# main END *****************************************************


if __name__ == "__main__":
    sys.exit(main())
