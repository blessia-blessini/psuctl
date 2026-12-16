#![deny(warnings)]
// The psuctl command. Up to 0.7.x it was also built as `ka3005p` (drop-in for
// upstream); from 0.8.0 on there is only psuctl.
use anyhow::Context;
use clap::{CommandFactory, FromArgMatches};
use std::convert::TryInto;
use std::io::BufRead;
use std::process::exit;

//**************************************************************
// main
//**************************************************************
fn main() -> ::anyhow::Result<(), anyhow::Error> {
    human_panic::setup_panic!();
    env_logger::init();
    let args = parse_from(std::env::args_os())?;

    if let psuctl::cli::Command::List { verbose } = args.command {
        let devices = if verbose {
            // Verbose. List everything
            serialport::available_ports()?
        } else {
            // Just print devices and then exit
            psuctl::list_serial_ports()
        };

        println!("{:#?}", devices);
        exit(0);
    }

    let opened = if let Some(device) = args.device {
        // User specified a device. Use that
        psuctl::PowerSupply::new(&device)
    } else {
        // Otherwise find the device automatically
        psuctl::find_serial_port()
    };
    let mut serial = opened.map_err(|err| with_permission_hint(err, wants_bold()))?;

    match args.command {
        psuctl::cli::Command::Status => {
            println!("{}", serial.status()?);
        }
        psuctl::cli::Command::Interactive => {
            for line in std::io::BufReader::new(std::io::stdin()).lines() {
                let normalized = String::from(line?.trim());
                let mut argv: Vec<&str> = normalized.split(' ').collect();
                argv.insert(0, NAME);
                let arguments = parse_from(argv)?;
                serial.execute(
                    arguments
                        .command
                        .try_into()
                        .with_context(|| "unsupported command conversion")?,
                )?;
            }
        }
        _ => {
            serial.execute(
                args.command
                    .try_into()
                    .with_context(|| "unsupported command conversion")?,
            )?;
        }
    };
    exit(0);
}
// main END *****************************************************

/// The command name that --help and --version show, whatever the file is called.
const NAME: &str = "psuctl";

//**************************************************************
// parse_from
//**************************************************************
/// Parse the command line; on a usage error, --help or --version clap prints
/// and exits (exit code 2 or 0).
fn parse_from<I, T>(argv: I) -> anyhow::Result<psuctl::cli::Psuctl>
where
    I: IntoIterator<Item = T>,
    T: Into<std::ffi::OsString> + Clone,
{
    let matches = psuctl::cli::Psuctl::command()
        .name(NAME)
        .get_matches_from(argv);
    Ok(psuctl::cli::Psuctl::from_arg_matches(&matches)?)
}
// parse_from END ***********************************************

//**************************************************************
// with_permission_hint
//**************************************************************
/// If opening the port failed with "permission denied", put a hint on what to
/// do in front of the error (the original error stays, as "Caused by").
/// serialport reports it only on Linux and macOS (EACCES, serialport 4.8.1
/// src/posix/error.rs); on Windows "access denied" comes as NoDevice and gets
/// no hint. So no platform switch is needed.
fn with_permission_hint(err: anyhow::Error, bold: bool) -> anyhow::Error {
    if !is_permission_denied(&err) {
        return err;
    }
    let (on, off) = if bold {
        ("\x1b[1m", "\x1b[0m")
    } else {
        ("", "")
    };
    let hint = format!(
        "No permission to open the serial port of the power supply.\n\
         Add your user to the group that owns the port (usually dialout, on some\n\
         systems uucp; see: ls -l /dev/ttyACM0), then {on}log out and log in again, or restart{off}:\n\
         \x20   sudo usermod -aG dialout \"$USER\"\n\
         \x20   (the new group counts only for new logins; check with: groups)"
    );
    err.context(hint)
}
// with_permission_hint END *************************************

//**************************************************************
// is_permission_denied
//**************************************************************
/// True if any error in the chain is a "permission denied" from the serial port
/// library or from the operating system.
fn is_permission_denied(err: &anyhow::Error) -> bool {
    use std::io::ErrorKind::PermissionDenied;
    err.chain().any(|cause| {
        let serial = cause
            .downcast_ref::<serialport::Error>()
            .is_some_and(|e| e.kind() == serialport::ErrorKind::Io(PermissionDenied));
        let io = cause
            .downcast_ref::<std::io::Error>()
            .is_some_and(|e| e.kind() == PermissionDenied);
        serial || io
    })
}
// is_permission_denied END *************************************

//**************************************************************
// wants_bold
//**************************************************************
/// Bold (an ANSI escape) only on a terminal that understands it: stderr is a
/// terminal, TERM is set and not "dumb", NO_COLOR is not set. Otherwise plain
/// text - e.g. in a log file or an old Windows console.
fn wants_bold() -> bool {
    use std::io::IsTerminal;
    bold_allowed(
        std::io::stderr().is_terminal(),
        std::env::var("TERM").ok().as_deref(),
        std::env::var_os("NO_COLOR").is_some(),
    )
}
// wants_bold END ***********************************************

//**************************************************************
// bold_allowed
//**************************************************************
fn bold_allowed(is_terminal: bool, term: Option<&str>, no_color: bool) -> bool {
    is_terminal && !no_color && term.is_some_and(|t| !t.is_empty() && t != "dumb")
}
// bold_allowed END *********************************************

#[cfg(test)]
mod tests {
    use super::*;

    fn permission_denied() -> anyhow::Error {
        serialport::Error::new(
            serialport::ErrorKind::Io(std::io::ErrorKind::PermissionDenied),
            "Permission denied",
        )
        .into()
    }

    #[test]
    fn permission_denied_gets_the_hint_and_keeps_the_cause() {
        let err = with_permission_hint(permission_denied(), false);
        let text = format!("{err:#}");
        assert!(text.contains("usermod -aG dialout"), "{text}");
        assert!(
            text.contains("log out and log in again, or restart"),
            "{text}"
        );
        assert!(
            text.ends_with("Permission denied"),
            "original error kept: {text}"
        );
        assert!(
            !text.contains('\x1b'),
            "no escape codes when not bold: {text}"
        );
    }

    #[test]
    fn bold_marks_only_the_log_out_part() {
        let text = format!("{:#}", with_permission_hint(permission_denied(), true));
        assert!(
            text.contains("\x1b[1mlog out and log in again, or restart\x1b[0m"),
            "{text}"
        );
    }

    #[test]
    fn os_permission_denied_counts_too() {
        let io = std::io::Error::from(std::io::ErrorKind::PermissionDenied);
        let text = format!("{:#}", with_permission_hint(io.into(), false));
        assert!(text.contains("dialout"), "{text}");
    }

    #[test]
    fn other_errors_stay_unchanged() {
        let missing =
            serialport::Error::new(serialport::ErrorKind::NoDevice, "No such file or directory");
        let text = format!("{:#}", with_permission_hint(missing.into(), true));
        assert_eq!(text, "No such file or directory");
        let none = with_permission_hint(anyhow::anyhow!("No Power Supply Found!"), true);
        assert_eq!(format!("{none:#}"), "No Power Supply Found!");
    }

    #[test]
    fn bold_only_on_a_real_terminal() {
        assert!(bold_allowed(true, Some("xterm-256color"), false));
        assert!(
            !bold_allowed(false, Some("xterm-256color"), false),
            "not a terminal"
        );
        assert!(
            !bold_allowed(true, None, false),
            "no TERM (old Windows console)"
        );
        assert!(!bold_allowed(true, Some("dumb"), false));
        assert!(!bold_allowed(true, Some(""), false));
        assert!(!bold_allowed(true, Some("xterm"), true), "NO_COLOR set");
    }
}
