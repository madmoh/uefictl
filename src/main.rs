mod contribute;
mod firmware;
mod knowledge;
mod readout;

use std::env;

const HELP: &str = "\
uefictl shows the firmware settings of this computer as the setup menu shows them.

Usage:
  uefictl [--all] [SEARCH]       Show the settings. SEARCH shows only matching settings.
  uefictl contribute [AGENT]     Start your coding agent to add knowledge for this board.

Options:
  --all        Also show hidden settings and settings in restricted menus.
  -h, --help   Show this help.
  -V, --version  Show the version.";

unsafe extern "C" {
    fn signal(signum: i32, handler: usize) -> usize;
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    // Use default SIGPIPE for readout pipelines. Agents can close stdin early.
    if args.first().is_none_or(|arg| arg != "contribute") {
        unsafe { signal(13, 0) };
    }
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["-h" | "--help"] => {
            println!("{HELP}\n");
            contribute::help();
        }
        ["-V" | "--version"] => println!("uefictl {}", env!("CARGO_PKG_VERSION")),
        ["contribute", "-h" | "--help"] => {
            println!("Usage: uefictl contribute [AGENT]");
            contribute::help();
        }
        ["contribute"] => contribute::run(None),
        ["contribute", agent] => contribute::run(Some(agent)),
        ["contribute", _, extra, ..] => {
            eprintln!("Unexpected argument {extra}. Usage: uefictl contribute [AGENT]");
            std::process::exit(2);
        }
        ["--all"] => readout::show(true, None),
        ["--all", search] => readout::show(true, Some(search)),
        [] => readout::show(false, None),
        [search] if !search.starts_with('-') => readout::show(false, Some(search)),
        _ => {
            eprintln!("{HELP}");
            std::process::exit(2);
        }
    }
}
