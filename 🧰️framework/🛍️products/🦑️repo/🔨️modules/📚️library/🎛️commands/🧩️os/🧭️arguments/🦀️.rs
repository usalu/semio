//! 🧭️ Argument laws of `os run`, ported from the TypeScript command; the neutral cases live in `🧫️fixtures/🔣️.json`.

use crate::Text;
use std::path::{Component, Path, PathBuf};

const VALUED: [&str; 4] = ["--host-driver-policy", "--node", "--param", "--policy"];
const POLICIES: [&str; 3] = ["laissez-faire", "normal", "vigilant"];
const USAGE: &str = "os run <bundle>.studio [--node <id>] [--watch] [--dry] [--param <parameter_id>=<value>]* [--policy <laissez-faire|normal|vigilant>]";

fn valid(option: &str, value: &str) -> bool {
    !(option == "--param" && !value.contains('=') || option == "--policy" && !POLICIES.contains(&value))
}

/// 🔎️ Finds an OS runner flag while respecting options that consume the next argument.
pub fn has_flag(args: &[String], flag: &str) -> bool {
    let (mut found, mut at) = (false, 0);
    let fallback = |found: bool| if flag == "--watch" { false } else { found };
    while at < args.len() {
        let arg = args[at].as_str();
        found |= arg == flag;
        if VALUED.contains(&arg) {
            at += 1;
            match args.get(at) {
                Some(value) if valid(arg, value) => {}
                _ => return fallback(found),
            }
        } else if arg.starts_with("--") && arg != "--watch" && arg != "--dry" {
            return fallback(found);
        }
        at += 1;
    }
    found
}

/// ✅ Rejects arguments the native OS runner cannot parse before starting a build.
pub fn validate(args: &[String]) -> Result<(), Text> {
    let (mut bundle, mut at) = (false, 0);
    while at < args.len() {
        let arg = args[at].as_str();
        if VALUED.contains(&arg) {
            at += 1;
            let value = args.get(at).ok_or_else(|| Text::new(format!("{arg} requires a value"), format!("{arg} benötigt einen Wert")))?;
            if arg == "--param" && !value.contains('=') {
                return Err(Text::new("--param must be of the form <parameter_id>=<value>", "--param muss die Form <parameter_id>=<wert> haben"));
            }
            if !valid(arg, value) {
                return Err(Text::new("--policy must be one of: laissez-faire, normal, vigilant", "--policy muss eines sein von: laissez-faire, normal, vigilant"));
            }
        } else if arg == "--watch" || arg == "--dry" {
        } else if arg.starts_with("--") {
            return Err(Text::new(format!("unknown flag {arg}"), format!("unbekannte Option {arg}")));
        } else {
            bundle = true;
        }
        at += 1;
    }
    if bundle { Ok(()) } else { Err(Text::new(format!("usage: {USAGE}"), format!("Verwendung: {USAGE}"))) }
}

/// ⚙️ Supplies the runner's authored host policy unless the caller chose one.
pub fn with_policy(args: &[String], policy: &str) -> Vec<String> {
    let mut result = args.to_vec();
    if !has_flag(args, "--host-driver-policy") {
        result.extend(["--host-driver-policy".to_owned(), policy.to_owned()]);
    }
    result
}

fn resolve(base: &Path, relative: &str) -> PathBuf {
    let joined = base.join(relative);
    let mut result = PathBuf::new();
    for part in joined.components() {
        match part {
            Component::ParentDir => { result.pop(); }
            Component::CurDir => {}
            other => result.push(other.as_os_str()),
        }
    }
    result
}

/// 🗂️ Resolves the same positional bundle accepted by the runner, skipping option values.
pub fn watch_bundle(args: &[String], cwd: &Path) -> Result<PathBuf, Text> {
    let (mut bundle, mut at) = (None, 0);
    while at < args.len() {
        let arg = args[at].as_str();
        if VALUED.contains(&arg) {
            at += 1;
            if at >= args.len() { return Err(Text::new(format!("{arg} requires a value"), format!("{arg} benötigt einen Wert"))); }
        } else if arg == "--watch" || arg == "--dry" {
        } else if arg.starts_with("--") {
            return Err(Text::new(format!("Unknown OS run option: {arg}"), format!("Unbekannte OS-Run-Option: {arg}")));
        } else {
            bundle = Some(arg);
        }
        at += 1;
    }
    bundle.map(|bundle| resolve(cwd, bundle)).ok_or_else(|| Text::new("OS watch requires a studio bundle", "OS-Watch benötigt ein Studio-Bündel"))
}
