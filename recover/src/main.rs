//! yourkeep-recover: offline recovery for YourKeep fragments.

use std::fs;
use std::io::{self, BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use yourkeep_recover::{group_fragments, parse_fragment, recover_group, safe_file_name, Group};

const USAGE: &str = "\
yourkeep-recover — offline recovery for YourKeep fragments (protocol v1)

USAGE:
    yourkeep-recover inspect <FILE|FOLDER>...
    yourkeep-recover recover <FILE|FOLDER>... [-o <FOLDER>] [--phrase-file <FILE>]

COMMANDS:
    inspect    List the backups found in the given fragments and whether
               each one can be recovered. Reads nothing secret.
    recover    Recover every backup that has enough fragments.

OPTIONS:
    -o, --output <FOLDER>    Where to write recovered files (default: ./Recovered).
                             Existing files are never overwritten.
    --phrase-file <FILE>     Read the 24-word recovery phrase from a file instead
                             of asking for it. Only needed for encrypted backups.
    -h, --help               Show this help.
    -V, --version            Show the version.

Folders are scanned one level deep. File names do not matter: fragments are
recognised by their content. Nothing is sent over the network.
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(code) => code,
        Err(msg) => {
            eprintln!("error: {msg}");
            ExitCode::from(2)
        }
    }
}

struct Options {
    inputs: Vec<PathBuf>,
    output: PathBuf,
    phrase_file: Option<PathBuf>,
}

fn run(args: &[String]) -> Result<ExitCode, String> {
    let Some(command) = args.first() else {
        print!("{USAGE}");
        return Ok(ExitCode::from(2));
    };
    match command.as_str() {
        "-h" | "--help" | "help" => {
            print!("{USAGE}");
            return Ok(ExitCode::SUCCESS);
        }
        "-V" | "--version" => {
            println!("yourkeep-recover {}", env!("CARGO_PKG_VERSION"));
            return Ok(ExitCode::SUCCESS);
        }
        _ => {}
    }

    let mut opts = Options {
        inputs: Vec::new(),
        output: PathBuf::from("Recovered"),
        phrase_file: None,
    };
    let mut rest = args[1..].iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "-o" | "--output" => {
                opts.output = rest.next().ok_or("missing folder after -o")?.into();
            }
            "--phrase-file" => {
                opts.phrase_file = Some(
                    rest.next()
                        .ok_or("missing file after --phrase-file")?
                        .into(),
                );
            }
            "-h" | "--help" => {
                print!("{USAGE}");
                return Ok(ExitCode::SUCCESS);
            }
            s if s.starts_with('-') && s.len() > 1 => return Err(format!("unknown option {s}")),
            _ => opts.inputs.push(arg.into()),
        }
    }
    if opts.inputs.is_empty() {
        return Err("give at least one fragment file or folder".into());
    }

    match command.as_str() {
        "inspect" => inspect(&opts),
        "recover" => recover(&opts),
        other => Err(format!("unknown command {other}; use inspect or recover")),
    }
}

/// Expands folders (one level) into files.
fn collect_files(inputs: &[PathBuf]) -> Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    for input in inputs {
        let meta = fs::metadata(input).map_err(|e| format!("{}: {e}", input.display()))?;
        if meta.is_dir() {
            let mut entries: Vec<PathBuf> = fs::read_dir(input)
                .map_err(|e| format!("{}: {e}", input.display()))?
                .filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| p.is_file())
                .collect();
            entries.sort();
            files.extend(entries);
        } else {
            files.push(input.clone());
        }
    }
    Ok(files)
}

fn load_groups(opts: &Options) -> Result<(Vec<Group>, usize), String> {
    let mut fragments = Vec::new();
    let mut skipped = 0;
    for path in collect_files(&opts.inputs)? {
        let Ok(bytes) = fs::read(&path) else {
            skipped += 1;
            continue;
        };
        match parse_fragment(&bytes) {
            Ok(f) => fragments.push(f),
            Err(_) => skipped += 1,
        }
    }
    Ok((group_fragments(fragments), skipped))
}

fn describe(group: &Group) -> String {
    let id = &group.object_id.to_string()[..8];
    let kind = if !group.is_supported() {
        format!(
            "format {}.{} (unsupported)",
            group.format_major, group.format_minor
        )
    } else if group.needs_phrase() {
        "encrypted (needs recovery phrase)".to_string()
    } else {
        "split (no encryption)".to_string()
    };
    let state = if group.is_recoverable() {
        "recoverable".to_string()
    } else {
        format!(
            "needs {} more",
            group.threshold.saturating_sub(group.fragments.len())
        )
    };
    format!(
        "{id}  {kind}  {}/{} fragments, any {} restore  — {state}",
        group.fragments.len(),
        group.fragment_count,
        group.threshold
    )
}

fn inspect(opts: &Options) -> Result<ExitCode, String> {
    let (groups, skipped) = load_groups(opts)?;
    if groups.is_empty() {
        println!("No YourKeep fragments found.");
    }
    for g in &groups {
        println!("{}", describe(g));
    }
    if skipped > 0 {
        println!("{skipped} other file(s) were not valid fragments and were ignored.");
    }
    let all_ok = !groups.is_empty()
        && groups
            .iter()
            .all(|g| g.is_recoverable() && g.is_supported());
    Ok(if all_ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

fn read_phrase(opts: &Options) -> Result<String, String> {
    if let Some(path) = &opts.phrase_file {
        return fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()));
    }
    if io::stdin().is_terminal() {
        rpassword::prompt_password("Recovery phrase (24 words, not shown): ")
            .map_err(|e| e.to_string())
    } else {
        let mut line = String::new();
        io::stdin()
            .lock()
            .read_line(&mut line)
            .map_err(|e| e.to_string())?;
        Ok(line)
    }
}

/// A path in `dir` for `name` that does not exist yet: "name (2).ext", ...
fn unused_path(dir: &Path, name: &str) -> PathBuf {
    let candidate = dir.join(name);
    if !candidate.exists() {
        return candidate;
    }
    let (stem, ext) = match name.rfind('.') {
        Some(dot) if dot > 0 => (&name[..dot], &name[dot..]),
        _ => (name, ""),
    };
    (2..)
        .map(|n| dir.join(format!("{stem} ({n}){ext}")))
        .find(|p| !p.exists())
        .expect("some free name")
}

fn recover(opts: &Options) -> Result<ExitCode, String> {
    let (groups, skipped) = load_groups(opts)?;
    if groups.is_empty() {
        println!("No YourKeep fragments found.");
        return Ok(ExitCode::from(1));
    }
    let mut phrase: Option<String> = None;
    let mut recovered = 0;
    let mut failed = 0;

    for g in &groups {
        let id = &g.object_id.to_string()[..8];
        if !g.is_recoverable() || !g.is_supported() {
            println!("skip     {}", describe(g));
            failed += 1;
            continue;
        }
        if g.needs_phrase() && phrase.is_none() {
            phrase = Some(read_phrase(opts)?);
        }
        match recover_group(g, phrase.as_deref()) {
            Ok(file) => {
                fs::create_dir_all(&opts.output)
                    .map_err(|e| format!("{}: {e}", opts.output.display()))?;
                let name = safe_file_name(file.filename.as_deref(), &format!("recovered-{id}"));
                let path = unused_path(&opts.output, &name);
                let mut out = fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&path)
                    .map_err(|e| format!("{}: {e}", path.display()))?;
                out.write_all(&file.bytes)
                    .map_err(|e| format!("{}: {e}", path.display()))?;
                println!("ok       {id}  -> {}", path.display());
                recovered += 1;
            }
            Err(e) => {
                println!("failed   {id}  {e}");
                failed += 1;
            }
        }
    }
    if skipped > 0 {
        println!("{skipped} other file(s) were not valid fragments and were ignored.");
    }
    println!("{recovered} recovered, {failed} not recovered.");
    Ok(if failed == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}
