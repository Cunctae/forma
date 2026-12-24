#![forbid(unsafe_code)]

mod import;
mod targets;

use cunctae_tessera::{Token, load};
use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::io::{Read, Write};
use std::process::ExitCode;

const MAX_FILE: u64 = 10 * 1024 * 1024;

const USAGE: &str = "\
Usage:
  forma check <tokens.json>                 Validate a token file for every target
  forma build --target <name> <tokens.json> Print the code for one target: web, apple
  forma import <styles.css>                 Print a token file made from CSS custom properties
";

// ponytail: every command prints to standard output, because a target is one file today.
// Components will need an output folder, with the write rules from SPEC.md.
fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let words: Vec<&str> = args
        .iter()
        .map(|a| a.to_str().unwrap_or_default())
        .collect();
    let result = match words[..] {
        ["check", _] => check(&args[1]),
        ["build", "--target", target, _] => build(target, &args[3]),
        ["build", _, "--target", target] => build(target, &args[1]),
        ["import", _] => import(&args[1]),
        ["help" | "--help" | "-h"] => print(USAGE),
        _ => {
            eprint!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(errors) => {
            for error in errors {
                eprintln!("error: {error}");
            }
            ExitCode::FAILURE
        }
    }
}

type Result<T> = std::result::Result<T, Vec<String>>;

fn check(path: &OsStr) -> Result<()> {
    let tokens = load(&read(path)?)?;
    let mut errors = Vec::new();
    for (name, target) in [("web", targets::web as Target), ("apple", targets::apple)] {
        match target(&tokens) {
            Ok(output) => note(output.notes.iter().map(|n| format!("{name}: {n}"))),
            Err(e) => errors.extend(e.iter().map(|e| format!("{name}: {e}"))),
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    print(&format!("{} tokens are valid\n", tokens.len()))
}

type Target = fn(&[Token]) -> Result<targets::Output>;

fn build(target: &str, path: &OsStr) -> Result<()> {
    let target: Target = match target {
        "web" => targets::web,
        "apple" => targets::apple,
        _ => return Err(vec![format!("unknown target {target:?}, use web or apple")]),
    };
    let output = target(&load(&read(path)?)?)?;
    note(output.notes);
    print(&output.text)
}

fn import(path: &OsStr) -> Result<()> {
    let (tokens, notes) = import::css(&read(path)?);
    note(notes);
    print(&format!("{tokens:#}\n"))
}

fn read(path: &OsStr) -> Result<String> {
    let mut text = String::new();
    File::open(path)
        .and_then(|file| file.take(MAX_FILE + 1).read_to_string(&mut text))
        .map_err(|e| vec![format!("cannot read {path:?}: {e}")])?;
    if text.len() as u64 > MAX_FILE {
        return Err(vec![format!("{path:?} is larger than 10 MB")]);
    }
    Ok(text)
}

fn note(notes: impl IntoIterator<Item = String>) {
    for note in notes {
        eprintln!("note: {note}");
    }
}

fn print(text: &str) -> Result<()> {
    std::io::stdout()
        .write_all(text.as_bytes())
        .map_err(|e| vec![format!("cannot write the output: {e}")])
}
