# Microsoft Store listing — psuctl

Texts to paste into Partner Center (Apps and games → psuctl, Store ID `9N231281312K`). Kept here so
the listing changes with the program, in review like any other file. Partner Center shows a character
counter for every field; the limits below are the ones it showed when this was written: check them there.

The package itself is made by CI (job `msix-bundle`, artifact `psuctl-msixbundle`:
`psuctl_<version>.msixbundle`); see `Package.appxmanifest` beside this file.

## 1. Product setup and properties

| Field | Value |
| :--- | :--- |
| Category | Developer tools |
| Privacy policy URL | <https://github.com/blessia-blessini/psuctl/blob/dev/PRIVACY.md> |
| Website | <https://github.com/blessia-blessini/psuctl> |
| Support contact info | <https://github.com/blessia-blessini/psuctl/issues> |
| Product declarations | does not access, collect or transmit personal information; no in-app purchases; no ads |
| System requirements — notes | Requires a KA3005P-compatible bench power supply connected by USB (or RS232 with an adapter). Runs in a terminal (Windows Terminal, PowerShell or Command Prompt). |
| Age rating questionnaire | utility, no user-generated content, no communication between users, no purchases, no location |

## 2. Store listing (English)

**Product name:** psuctl

**Short description** (up to 1,000 characters; shown at the top of the listing):

> Command-line control of KA3005P-compatible bench power supplies from any terminal: set voltage and
> current, switch the output, read the measured values, and script it all. No account, no telemetry,
> no network.

**Description** (up to 10,000 characters):

> psuctl is a command-line program for laboratory bench power supplies of the KA3005P family — such as
> Korad KA3005P and KD3005P, Tenma 72-2540 and RS PRO RS6005P — connected by their USB serial port.
>
> After installing, open a terminal (Windows Terminal, PowerShell or Command Prompt) and type psuctl —
> or start psuctl from the Start menu: it opens a Command Prompt with psuctl ready to use.
>
> Examples:
>   psuctl list            find the connected supplies
>   psuctl status          measured and set voltage and current, mode, output state
>   psuctl voltage 5.0     set 5 V
>   psuctl current 0.5     limit the current to 0.5 A
>   psuctl power on        switch the output on (power off: off)
>   psuctl ovp on          over-voltage protection (ocp: over-current)
>   psuctl save 1          store the panel settings in memory 1 to 5 (load 1: recall)
>   psuctl interactive     read commands line by line, for scripted ramps and tests
>   psuctl --help          all commands
>
> The supply is found by its USB identity; with several supplies, or an RS232 adapter, name the port:
> psuctl -d COM5 status. Exit codes make it easy to use from scripts: 0 done, 1 error (for example no
> supply found), 2 wrong usage.
>
> Requirements: a KA3005P-compatible power supply connected by USB (or RS232 with an adapter). Windows
> 10 and 11 normally need no driver; if the supply shows as an unknown device, install the
> manufacturer's USB serial driver.
>
> Privacy: psuctl collects nothing. It has no server, no account, no telemetry and no network
> connection; it talks only to the power supply.
>
> Also available, not part of this Store package: the same program for Linux and macOS, a Python module
> (pip install psuctl) and a Rust library (crates.io: psuctl) — see the website. psuctl is free and open
> source (MIT or Apache-2.0); its third-party licences are in THIRD-PARTY-NOTICES.md inside the package.
>
> psuctl is maintained independently. It is not affiliated with or endorsed by Korad, Tenma, RS,
> Velleman or Stamos; brand and model names are trademarks of their owners and name only the supplies
> psuctl works with.

**What's new in this version** (0.7.51):

> First release in the Microsoft Store. Windows on x64 and Arm64.

**Product features** (up to 20, each up to 200 characters):

1. Set voltage and current limit of KA3005P-compatible bench power supplies from the command line
2. Switch the output on and off; over-voltage and over-current protection on and off
3. Read measured voltage and current, the setpoints, the regulation mode (CV/CC) and the output state
4. Finds the supply by its USB identity; any serial port can be named with -d
5. Interactive mode reads commands line by line, for scripted voltage ramps and automated tests
6. Clear exit codes for scripts: 0 done, 1 error, 2 wrong usage
7. Native on Windows x64 and Arm64; no account, no telemetry, no network connection

**Search terms** (up to 7):

`power supply`, `bench power supply`, `KA3005P`, `serial`, `lab`, `CLI`, `psu`

**Copyright and trademark info:**

> © 2016 Nicola Coretti, © 2026 Blessia. MIT OR Apache-2.0.

**Screenshots** (at least one, desktop, 1366 × 768 or larger): [screenshots/psuctl-status.png](screenshots/psuctl-status.png),
1366 × 768, real output from a connected supply (`--version`, `status`, `ovp on`, `power on`). Taken with
a script that sizes the window exactly and shows a neutral `PS> ` prompt. Never show `psuctl list`
unedited: it prints the USB serial number of the supply.

**Store logos:** the listing's own 1:1 logo (300 × 300 or larger) is uploaded separately from the
package's logos (`Assets/`); use the same lightning-bolt design until a final one exists.

## 3. Submission options

**Restricted capability `runFullTrust` — why it is needed:**

> psuctl is a packaged Win32 command-line program (desktop application). It needs full trust to run as
> a console program from the terminal through its execution alias and to open the serial (COM) port of
> the connected power supply. It has no network access and no background tasks.

**Notes for certification:**

> psuctl is a command-line program without a window of its own. Its Start menu entry opens a Command
> Prompt that shows how to use psuctl, runs "psuctl --version" and stays open for typing commands; the
> user closes it (type exit, or close the window). In every terminal psuctl is available through its alias.
> To test: start psuctl from the Start menu (or open Windows Terminal or PowerShell), and run
>   psuctl --help        prints the commands, exit code 0
>   psuctl --version     prints "psuctl 0.7.51"
>   psuctl list          without a power supply attached prints [] (no supply found), exit code 0
>   psuctl status        without a power supply prints an error on stderr, exit code 1
> Full use needs a KA3005P-compatible bench power supply on USB, which testers will not have; the
> commands above exercise the program without one.

## 4. After certification

- Check the install from the Store on a clean machine: `psuctl --version` in a new terminal.
- The Store badge for the README and the release page: the Store ID is `9N231281312K`
  (`https://get.microsoft.com/installer/download/9n231281312k?referrer=appbadge`).
