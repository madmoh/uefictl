use crate::{catalog, firmware};
use std::{
    env,
    ffi::CString,
    fs,
    io::{self, IsTerminal, Write},
    os::unix::fs::{DirBuilderExt, PermissionsExt},
    path::{Path, PathBuf},
    process::{self, Command, Stdio},
};

const GUIDE: &str = include_str!("../guides/contribute.md");

enum Launch {
    Prompt(&'static [&'static str]),
    Pipe,
    Thread,
}

use Launch::*;

const AGENTS: &[(&str, Launch)] = &[
    ("claude", Prompt(&[])),
    ("codex", Prompt(&[])),
    ("agy", Prompt(&["-i"])),
    ("opencode", Prompt(&["--prompt"])),
    ("pi", Prompt(&[])),
    ("copilot", Prompt(&["-i"])),
    ("gemini", Prompt(&["-i"])),
    ("qwen", Prompt(&["-i"])),
    ("codebuddy", Prompt(&[])),
    ("amp", Pipe),
    ("cline", Prompt(&["-i"])),
    ("droid", Prompt(&[])),
    ("kilo", Prompt(&["--prompt"])),
    ("auggie", Prompt(&[])),
    ("qoder", Prompt(&["-i"])),
    ("t3", Thread),
];

fn executable(name: &str) -> Option<PathBuf> {
    env::split_paths(&env::var_os("PATH")?)
        .map(|dir| dir.join(name))
        .find(|path| {
            let c_path = CString::new(path.as_os_str().as_encoded_bytes()).unwrap();
            // SAFETY: The path is NUL-terminated and lives through the call.
            path.is_file() && unsafe { libc::access(c_path.as_ptr(), libc::X_OK) == 0 }
        })
        .and_then(|path| std::path::absolute(path).ok())
}

fn installed(
    requested: Option<&str>,
) -> impl Iterator<Item = (&'static str, &'static Launch, PathBuf)> {
    AGENTS
        .iter()
        .filter(move |(name, _)| requested.is_none_or(|agent| agent == *name))
        .filter_map(|(name, mode)| executable(name).map(|path| (*name, mode, path)))
}

pub fn help() {
    let agents: Vec<_> = installed(None).map(|(name, _, _)| name).collect();
    if agents.is_empty() {
        println!("No coding agents found on PATH.");
    } else {
        println!("Coding agents: {}", agents.join(", "));
    }
}

pub fn run(requested: Option<&str>) {
    let mut candidates = installed(requested).peekable();
    if candidates.peek().is_none() {
        match requested {
            Some(name) if !AGENTS.iter().any(|(agent, _)| *agent == name) => {
                eprintln!("Unknown coding agent {name}. See uefictl contribute --help.");
                process::exit(2);
            }
            Some(name) => eprintln!("Cannot execute {name} from PATH."),
            None => eprintln!("Cannot execute a supported coding agent from PATH."),
        }
        process::exit(1);
    }

    let id = firmware::identity();
    let known = catalog::find(&id.vendor, &id.board, &id.bios).is_some();
    let [vendor, board, bios] = [id.vendor.as_str(), &id.board, &id.bios].map(label);
    let dir = workspace([vendor, board, bios]).unwrap_or_else(|error| {
        eprintln!("Cannot prepare the contribution workspace: {error}");
        process::exit(1);
    });
    eprintln!("Board: {vendor} {board} · BIOS version: {bios}");

    for (name, mode, path) in candidates {
        let prompt = format!(
            "{GUIDE}\n\n## Contribution details\n\n\
             - Coding agent command: {name}\n- Resume command: uefictl contribute {name}\n\
             - Board vendor: {vendor}\n- Board: {board}\n- BIOS version: {bios}\n\
             - uefictl version: {}\n- Knowledge for this board identity: {}\n- Repository: {}\n",
            env!("CARGO_PKG_VERSION"),
            if known { "yes" } else { "no" },
            env!("CARGO_PKG_REPOSITORY")
        );
        eprintln!("Starting {name} in {}", dir.display());
        match start(mode, &path, &dir, &prompt) {
            Ok(child) => {
                finish(child, name, &prompt);
                if matches!(mode, Thread) {
                    eprintln!("Continue in the new T3 Code thread.");
                }
                return;
            }
            Err(error) => {
                eprintln!("Cannot start {name}: {error}");
                if requested.is_some() {
                    failed(name, 1);
                }
            }
        }
    }
    process::exit(1);
}

fn start(mode: &Launch, path: &Path, dir: &Path, prompt: &str) -> io::Result<process::Child> {
    let command = || {
        let mut cmd = Command::new(path);
        cmd.current_dir(dir).env("PWD", dir);
        cmd
    };
    if !matches!(mode, Thread) && !io::stdin().is_terminal() {
        eprintln!("Use an interactive terminal to answer the coding agent.");
    }
    match mode {
        Prompt(args) => command().args(*args).arg(prompt).spawn(),
        Pipe => command().stdin(Stdio::piped()).spawn(),
        Thread => {
            register_project(command())?;
            command().args(["thread", "start", ".", prompt]).spawn()
        }
    }
}

// Once an agent starts, never retry the task with another provider.
fn finish(mut child: process::Child, name: &str, prompt: &str) {
    let mut sent = Ok(());
    if let Some(mut pipe) = child.stdin.take() {
        sent = pipe.write_all(prompt.as_bytes());
    }
    let status = child.wait();
    match sent.and(status) {
        Ok(status) if status.success() => (),
        Ok(status) => failed(name, status.code().unwrap_or(1)),
        Err(error) => {
            eprintln!("Cannot communicate with {name}: {error}");
            failed(name, 1);
        }
    }
}

fn failed(name: &str, code: i32) -> ! {
    eprintln!("Retry with uefictl contribute {name} after you resolve the error.");
    if let Some((other, _, _)) = installed(None).find(|(agent, _, _)| *agent != name) {
        eprintln!("To use another agent, run uefictl contribute {other}.");
    }
    process::exit(code);
}

// Register the exact root. A thread lookup can select a parent project.
fn register_project(mut command: Command) -> io::Result<()> {
    let add = command.args(["project", "add", "."]).output()?;
    let output = [add.stderr, add.stdout].concat();
    let message = String::from_utf8_lossy(&output);
    if add.status.success()
        || message.contains("ProjectAlreadyExistsError")
        || message.contains("An active project already exists for")
    {
        return Ok(());
    }
    Err(io::Error::other(format!(
        "Check the T3 Code server and CLI version. Project registration failed ({}). {message}",
        add.status
    )))
}

fn label(value: &str) -> &str {
    match value.to_ascii_lowercase().as_str() {
        "" | "default string" | "to be filled by o.e.m." | "unknown" | "none" | "not specified" => {
            "unavailable"
        }
        _ => value,
    }
}

fn workspace(identity: [&str; 3]) -> io::Result<PathBuf> {
    let data = env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| {
            env::home_dir()
                .filter(|home| home.is_absolute())
                .map(|home| home.join(".local/share"))
        })
        .ok_or_else(|| io::Error::other("Set HOME or XDG_DATA_HOME."))?;
    // Escape separators and special path components in firmware-supplied names.
    let mut workspace = data.join("uefictl");
    for value in identity {
        let escaped = value.replace('%', "%25").replace('/', "%2F");
        workspace.push(format!("_{escaped}"));
    }
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&workspace)?;
    if workspace.is_symlink() {
        return Err(io::Error::other("The workspace is a symbolic link."));
    }
    let dir = fs::File::open(&workspace)?;
    if dir.metadata()?.permissions().mode() & 0o077 != 0 {
        dir.set_permissions(fs::Permissions::from_mode(0o700))?;
    }
    Ok(workspace)
}
