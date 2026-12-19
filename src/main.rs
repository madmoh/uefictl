mod catalog;
mod contribute;
mod firmware;
mod knowledge;
mod readout;

use std::env;

const HELP: &str = concat!(
    env!("CARGO_PKG_DESCRIPTION"),
    "

Usage:
  uefictl                        Show the readout as YAML.
  uefictl contribute [AGENT]     Start your coding agent to add knowledge for this board.

Options:
  -h, --help     Show this help.
  -V, --version  Show the version."
);

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    // Use default SIGPIPE for readout pipelines. Agents can close stdin early.
    if args.first().is_none_or(|arg| arg != "contribute") {
        // SAFETY: SIG_DFL restores the system handler without a Rust callback.
        unsafe { libc::signal(libc::SIGPIPE, libc::SIG_DFL) };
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
        [] => readout::show(),
        _ => {
            eprintln!("{HELP}");
            std::process::exit(2);
        }
    }
}
