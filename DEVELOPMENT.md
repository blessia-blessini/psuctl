# psuctl — development

For people who build, test or release psuctl. To install and use it, see [README.md](README.md);
how it works inside: [ARCHITECTURE.md](ARCHITECTURE.md).

**Terms used here:** *CI* (continuous integration): GitHub Actions builds and tests every change,
defined in `.github/workflows/`. A *wheel* (`.whl`) is a ready-built Python package, an *sdist*
the Python source package. *Smoke test*: a short check that the built program starts and answers
sensibly. *MSIX* is the Microsoft Store package format; *Partner Center* the Store's website for
publishers. *Trusted Publishing*: crates.io and PyPI accept uploads from this repository's CI
without a stored password or token. *gh* is the GitHub command-line tool. *FOSS*: free and
open-source software. *Copyleft*: a licence that asks for the source of the library to be passed
on (here MPL-2.0, the Mozilla Public License 2.0). *SBOM*: software bill of materials, the list of
every component in a build; *CycloneDX* is its file format here. *ORT* (OSS Review Toolkit, OSS =
open-source software) and *ScanCode* are licence scanners. *Licence gate*: the check that fails CI
when a licence is not allowed. *Legattice* is a separate open-source project by the same
maintainer: CI and FOSS-scan commands (scan, notices, licence gate, MSIX package) that psuctl's
workflows call. *Artifact*: a file that a workflow run keeps for download. In Rust, a *crate* is
one library or one program (a *package*, the thing that is published, holds one or more), a
*workspace* several packages built together, and a *feature* an optional part of a
crate switched on at build time; *Cargo.toml* names a crate's version and dependencies, and
*Cargo.lock* is the file in which Cargo records the exact version of every dependency; *pyo3* is the library that connects Rust and Python.

## Building
To build psuctl yourself (for example to change it), you need [Git](https://git-scm.com) and
[Rust](https://rustup.rs); on Windows also the Visual Studio Build Tools with "Desktop development
with C++" (the linker). To just use psuctl, see [README.md — Installation](README.md#installation).
Work happens on the branch `dev` (the default branch); base pull requests on it.
```bash
git clone https://github.com/blessia-blessini/psuctl.git
cd psuctl
cargo build --release
```
This builds `target/release/psuctl` (`.exe` on Windows). No system library is needed: on Linux the supply is detected
through `/sys/class/tty`, without libudev (a Linux device library that upstream needed).

To run the tests on your machine (no supply needed; what each kind covers:
[ARCHITECTURE.md, section 6](ARCHITECTURE.md#6-tests)):
```bash
cargo test                        # the unit tests and the examples in the documentation
python scripts/test_scripts.py    # the unit tests of the scripts (python3 on Linux and macOS, py -3 on Windows, if "python" is not found)
```

Optional: the `justfile` holds short forms for [just](https://github.com/casey/just), a command
runner (`cargo install just`): `just` runs `cargo fix`, `cargo fmt` and the tests; `just datasheets`
downloads the supply's manuals.

## Python bindings
The Python module is built from this repository with [maturin](https://www.maturin.rs)
inside a **virtual environment (venv)** in `.venv/`: maturin and the module are installed
into the venv only, never into the system Python. Step-by-step instructions for
Windows, macOS and Linux: [python/README.md — Building from Source](python/README.md#building-from-source).

The code is `src/py_module.rs`, behind the Cargo feature `python_module` (as upstream). maturin
builds the wheel from the small crate `python-module/` (`pyproject.toml` at the repository root
names it, so `maturin` runs from the root), which only switches that feature on; it
is not published, but being part of the Cargo workspace it lets tools that ignore optional
features (the FOSS scan) see pyo3 and everything else compiled into the wheel.
Rust projects that switch `python_module` on themselves get pyo3 **0.29** (upstream 0.7.0 used
0.27; raised for security fixes), so their own pyo3 must be 0.29 as well.

## Smoke tests
`scripts/smoke_test.py` (Python 3.8+, standard library only) runs elementary checks
against a built CLI and, with `--python`, the installed Python module.

**Without hardware** — what CI runs: version, help, `list`, exit code 2 on bad usage,
exit code 1 and no panic for a missing device; with `--python` also import,
`list_power_supplies()`, a `PsuError` (catchable as `Exception`) for a missing device, the old import name
`ka3005p`, and that the type information (`.pyi`) names exactly the members of the module.

With `--python`, run it with the Python into which the module was installed (the activated
`.venv`, see *Python bindings* above); without `--python` only the CLI is checked.

```bash
cargo build --release
python scripts/smoke_test.py --cli target/release/psuctl --python       # Windows: target\release\psuctl.exe
python scripts/smoke_test.py --python                                   # only the installed module
```

**With hardware** — add `--device <port>` (e.g. `COM5`, `/dev/ttyACM0`; `psuctl list` shows it).
This additionally reads the status, sets the voltage and current **setpoints** to test values,
reads them back and restores the originals; it runs `idn` and `measure`, and checks that `save`
and `load` refuse the memory numbers 0 and 6. It never stores into or recalls one of the supply's
memories. **The output must be off**: the test refuses to
run (exit code 2) if it is on, and never switches it on. Still, disconnect any load first.

```bash
python scripts/smoke_test.py --cli target/release/psuctl --python --device /dev/ttyACM0
```

The last line says whether hardware was tested: `hardware: RUN on <port>` or
`hardware: NOT RUN`. Exit code 0 = all passed, 1 = a check failed, 2 = usage or precondition.

## Continuous integration
`.github/workflows/ci.yml` runs on pushes to `master`/`main`/`dev`, on pushes of a tag, on pull
requests and on demand (Actions tab, *Run workflow*):

1. **lint** — `cargo fmt --check`, `cargo clippy -D warnings` (whole workspace, and with the Python
   module), unit tests of the scripts (`python scripts/test_scripts.py`). *fmt* checks the code
   layout, *clippy* finds common mistakes.
   **notices** — Legattice checks that `foss/THIRD-PARTY-NOTICES.md` is current and was made from
   this `Cargo.lock` (see *Third-party licences* below), checks every licence against Legattice's
   licence policy and the maintainer's decisions, and runs `cargo audit` (known vulnerabilities).
   On a tag any of these failing stops the run; otherwise outdated notices are a warning (the
   wheels and the release files then carry no notices, and no MSIX package is made) and the audit
   only reports.
2. **build + smoke test** — on native GitHub-hosted runners, each with unit tests, release CLI,
   Python wheel (with the third-party notices inside), wheel install and the smoke test
   **without hardware** (on the three x64 runners also on Python 3.8, the oldest supported):

   | | x64 (AMD64) | arm64 |
   | :--- | :--- | :--- |
   | Linux | `ubuntu-22.04` | `ubuntu-22.04-arm` |
   | Windows | `windows-latest` | `windows-11-arm` |
   | macOS | `macos-15-intel` | `macos-latest` (Apple Silicon) |

3. **macOS universal** — combines both macOS CLI builds with Apple's tool `lipo` into one binary for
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
6. **crate-api** — `cargo publish --dry-run`, then `api-test/`, a program that uses every public
   item of psuctl, runs against the packaged crate, as a user's project would get it. Then the
   drop-in test `api-test/dropin-0.7.0/`: a program written for the original `ka3005p` 0.7.0,
   unchanged, with only its dependency line renamed to psuctl.

**Releasing:** first raise `version` in `Cargo.toml` (`[workspace.package]`; the Python package,
the MSIX package and the release files take it from there), run `cargo build` so that
`Cargo.lock` follows, merge that into `dev`, run the FOSS scan and merge its pull request (see
*Third-party licences*). Then push a tag. Any tag makes a GitHub Release with all files and `DOWNLOADS.md`
as its text, once every build and test above passed. Only the tag **`v<version>`** (the version
in `Cargo.toml`) also publishes the packages, in this order, each followed by a test of what was
published — the rehearsal on TestPyPI first, so nothing permanent is published before it passed:

| Job (each starts when the one above passed) | Publishes / tests | Also waits for |
| :--- | :--- | :--- |
| testpypi-publish | wheels + sdist on TestPyPI (rehearsal) | — |
| testpypi-install | `pip install psuctl` (wheel only) from TestPyPI + smoke test, 8 runner/Python pairs (the newest Python on Linux x64 and arm64, Windows x64 and arm64, macOS arm64; Python 3.8 on Linux, Windows and macOS x64) | — |
| crate-publish | `psuctl` on crates.io | approval (environment `crates-io`) |
| crate-verify | `api-test/` and the drop-in test `api-test/dropin-0.7.0/` against `psuctl` from crates.io | — |
| pypi-publish | wheels + sdist on PyPI | approval (environment `pypi`) |
| pypi-install | the same pip test from PyPI | — |

If a job fails after a publish, use *Re-run failed jobs* (never *Re-run all jobs*: it would publish
to crates.io again, which refuses a version it already has, and the run would fail); an upload to
TestPyPI or PyPI that stopped halfway is completed by the re-run. A running tag run is never
cancelled by a newer push.

```bash
git switch dev && git pull      # the tag must point at dev with the notices pull request merged
git tag v0.8.2 && git push origin v0.8.2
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
  this repository, workflow `ci.yml`, environment `pypi` (for test.pypi.org: `testpypi`).

The arm64 Linux and Windows runners are free for public repositories only (a private fork cannot
run those jobs on the free plan).

## Third-party licences (FOSS scan)

psuctl's binaries and wheels contain about 100 open-source libraries; their licences ask that
their notices go with every copy. These come from a scan, never written by hand:

1. **Scan** — Actions → *FOSS scan* → *Run workflow* (`.github/workflows/foss-scan.yml`). It runs
   [Legattice](https://github.com/blessia-blessini/legattice) (ORT + ScanCode) on the chosen
   branch: every licence and copyright in psuctl and its dependencies. Earlier results are
   reused, so a scan after small changes takes minutes. Its input *block_at* (`none` = default,
   `high`, `medium`, `low`) makes the run fail while an undecided finding of that severity or
   higher is left; `low` = any.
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
   | `foss/notices.json` | the same notices as machine-readable JSON |
   | `foss/notice-additions.json` | licences the decisions add beyond what packages declare, and which `Cargo.lock` was scanned |

5. **Release** — CI uses the notices only if `foss/notice-additions.json` names the `Cargo.lock`
   being built: after a dependency change, scan again and merge the pull request before tagging.
   The release gets one SBOM (CycloneDX) per build target, made by Legattice `release-files`
   (`psuctl_<version>_sbom.zip`); none of them is committed to the repository.
