//! psuctl-start: the Start menu entry of psuctl's Microsoft Store package.
//!
//! Prints how to use psuctl and whether a power supply is attached (it runs
//! `psuctl list`), then opens a Command Prompt (`cmd.exe /k`) in the
//! user's home folder that runs `psuctl --version` and stays open: the user types
//! psuctl commands there and closes the window when done. psuctl's own folder (the
//! package) is put in front of PATH, so `psuctl` is found even without the
//! Store's command alias.

use std::env;
use std::ffi::OsString;
use std::io::BufRead;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

/// The command shown first in the Command Prompt; it stays open afterwards (/k).
const CMD_ARGS: [&str; 3] = ["/k", "psuctl", "--version"];

/// The result of `psuctl list`, for the user.
const NO_SUPPLY: &str = "No power supply found: attach it by USB, then try: psuctl list";
const SUPPLY_FOUND: &str = "Power supply found: ready.";

//**************************************************************
// banner
//**************************************************************
/// The text printed before the Command Prompt starts.
fn banner() -> String {
    [
        "psuctl - control a Korad KA3005P (or compatible) bench power supply",
        "",
        "Connect your power supply by USB, then type for example:",
        "  psuctl status",
        "  psuctl voltage 5.0",
        "  psuctl power on",
        "",
        "psuctl --help shows all commands. Type exit or close this window when you are done.",
        "",
    ]
    .join("\n")
}
// banner END ***************************************************

//**************************************************************
// child_path
//**************************************************************
/// PATH for the Command Prompt: `own_dir` first, then the current PATH (if any).
fn child_path(own_dir: &Path, path: Option<OsString>) -> Result<OsString, env::JoinPathsError> {
    let mut dirs: Vec<PathBuf> = vec![own_dir.to_path_buf()];
    if let Some(p) = path {
        dirs.extend(env::split_paths(&p));
    }
    env::join_paths(dirs)
}
// child_path END ***********************************************

//**************************************************************
// supply_hint
//**************************************************************
/// The line for what `psuctl list` printed: `[]` means no supply is attached
/// (anything else is the listing of the supplies found).
fn supply_hint(list_output: &str) -> &'static str {
    if list_output.trim() == "[]" {
        NO_SUPPLY
    } else {
        SUPPLY_FOUND
    }
}
// supply_hint END **********************************************

//**************************************************************
// check_supply
//**************************************************************
/// Runs `psuctl list` from `own_dir`; None if it cannot run or fails (then the
/// user simply gets no hint).
fn check_supply(own_dir: &Path) -> Option<&'static str> {
    let out = Command::new(own_dir.join("psuctl.exe"))
        .arg("list")
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    Some(supply_hint(&String::from_utf8_lossy(&out.stdout)))
}
// check_supply END *********************************************

//**************************************************************
// wait_for_enter
//**************************************************************
/// Keeps an error readable: the window would close as soon as we exit.
fn wait_for_enter() {
    eprintln!("Press Enter to close this window.");
    let _ = std::io::stdin().lock().lines().next();
}
// wait_for_enter END *******************************************

//**************************************************************
// main
//**************************************************************
fn main() -> ExitCode {
    println!("{}", banner());
    let own_dir: Option<PathBuf> = env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf));
    if let Some(hint) = own_dir.as_deref().and_then(check_supply) {
        println!("{hint}\n");
    }

    let mut cmd = Command::new("cmd.exe");
    cmd.args(CMD_ARGS);
    // A failure here only loses the PATH shortcut; the Store's alias still works.
    if let Some(dir) = own_dir.as_deref() {
        if let Ok(path) = child_path(dir, env::var_os("PATH")) {
            cmd.env("PATH", path);
        }
    }
    if let Some(home) = env::var_os("USERPROFILE") {
        cmd.current_dir(home);
    }

    match cmd.status() {
        Ok(_) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("psuctl-start: cannot open the Command Prompt (cmd.exe): {err}");
            wait_for_enter();
            ExitCode::FAILURE
        }
    }
}
// main END *****************************************************

//**************************************************************
// tests
//**************************************************************
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn banner_names_the_device_examples_and_how_to_close() {
        let text = banner();
        assert!(text.contains("KA3005P"));
        for example in [
            "psuctl status",
            "psuctl voltage 5.0",
            "psuctl power on",
            "psuctl --help",
        ] {
            assert!(text.contains(example), "missing example: {example}");
        }
        assert!(text.contains("Type exit or close this window"));
    }

    #[test]
    fn empty_list_asks_to_attach_the_supply() {
        assert_eq!(supply_hint("[]\n"), NO_SUPPLY);
        assert_eq!(supply_hint("  []  "), NO_SUPPLY);
        assert!(NO_SUPPLY.contains("attach"));
    }

    #[test]
    fn a_listed_supply_is_reported_as_found() {
        let listing = "[\n    SerialPortInfo {\n        port_name: \"COM5\",\n    },\n]\n";
        assert_eq!(supply_hint(listing), SUPPLY_FOUND);
    }

    #[test]
    fn check_supply_without_psuctl_gives_no_hint() {
        assert_eq!(check_supply(Path::new("no-such-folder")), None);
    }

    #[test]
    fn command_prompt_stays_open_and_shows_the_version() {
        assert_eq!(CMD_ARGS, ["/k", "psuctl", "--version"]);
    }

    #[test]
    fn child_path_puts_own_folder_first_and_keeps_the_rest() {
        let own = PathBuf::from("pkg");
        let old = env::join_paths([PathBuf::from("a"), PathBuf::from("b")]).unwrap();
        let new = child_path(&own, Some(old)).unwrap();
        let dirs: Vec<PathBuf> = env::split_paths(&new).collect();
        assert_eq!(
            dirs,
            [PathBuf::from("pkg"), PathBuf::from("a"), PathBuf::from("b")]
        );
    }

    #[test]
    fn child_path_without_a_path_is_just_own_folder() {
        let new = child_path(Path::new("pkg"), None).unwrap();
        let dirs: Vec<PathBuf> = env::split_paths(&new).collect();
        assert_eq!(dirs, [PathBuf::from("pkg")]);
    }
}
// tests END ****************************************************
