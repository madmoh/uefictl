mod firmware;
mod knowledge;
mod readout;

use std::{env, os::unix::process::CommandExt, process::Command};

const HELP: &str = "\
uefictl shows the firmware settings of this computer as the setup menu shows them.

Usage:
  uefictl [--all] [SEARCH]       Show the settings. SEARCH shows only matching settings.
  uefictl contribute [AGENT]     Start your coding agent to add knowledge for this board.

Options:
  --all        Also show hidden settings and settings in restricted menus.
  AGENT        claude or codex. Without AGENT, uefictl uses the first one it finds.
  -h, --help   Show this help.
  -V           Show the version.";

const AGENTS: [&str; 2] = ["claude", "codex"];
const GUIDE: &str = include_str!("../guides/contribute.md");

unsafe extern "C" {
    fn signal(signum: i32, handler: usize) -> usize;
}

fn main() {
    // Stop quietly when the reader of the output closes it, for example `uefictl | head`.
    // SIGPIPE is 13 and SIG_DFL is 0 on Linux.
    unsafe { signal(13, 0) };
    let args: Vec<String> = env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["-h" | "--help"] => println!("{HELP}"),
        ["-V" | "--version"] => println!("uefictl {}", env!("CARGO_PKG_VERSION")),
        ["contribute"] => contribute(None),
        ["contribute", agent] => contribute(Some(agent)),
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

fn on_path(program: &str) -> bool {
    env::var_os("PATH")
        .is_some_and(|paths| env::split_paths(&paths).any(|dir| dir.join(program).is_file()))
}

fn contribute(agent: Option<&str>) {
    let Some(agent) = agent.or_else(|| AGENTS.into_iter().find(|a| on_path(a))) else {
        eprintln!(
            "uefictl found no coding agent. Install Claude Code or Codex, then run this command again."
        );
        std::process::exit(1);
    };
    if !AGENTS.contains(&agent) {
        eprintln!(
            "uefictl supports these coding agents: {}.",
            AGENTS.join(", ")
        );
        std::process::exit(2);
    }
    let id = firmware::identity();
    let known = knowledge::find(&id.vendor, &id.board, &id.bios).is_some();
    let repository = match env!("CARGO_PKG_REPOSITORY") {
        "" => "This build has no repository address. Ask the user where the uefictl repository is."
            .to_owned(),
        url => url.to_owned(),
    };
    let prompt = format!(
        "{GUIDE}\n\n## This computer\n\n- Board vendor: {}\n- Board: {}\n- BIOS version: {}\n\
         - uefictl version: {}\n- Knowledge for this board identity: {}\n- Repository: {repository}\n",
        id.vendor,
        id.board,
        id.bios,
        env!("CARGO_PKG_VERSION"),
        if known { "yes" } else { "no" },
    );
    let error = Command::new(agent).arg(prompt).exec();
    eprintln!("uefictl could not start {agent}: {error}");
    std::process::exit(1);
}
