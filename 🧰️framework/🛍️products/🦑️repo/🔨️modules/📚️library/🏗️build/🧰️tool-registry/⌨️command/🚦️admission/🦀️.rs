//! 🚦️ Projects the authored admission rule and filtered child environment of a registered tool.
use std::{collections::BTreeMap,ffi::OsString,path::{Path,PathBuf},sync::LazyLock};

pub use serde_json::Value as RegistryValue;

pub use semio_framework_capacity_run_request::cargo;

static ROUTE:LazyLock<RegistryValue> = LazyLock::new(|| {
    serde_json::from_str::<RegistryValue>(include_str!("🧬️schema/🔣️.json"))
        .expect("tool admission route")["definitions"]["Protocol"]["const"].clone()
});

fn text(value:&RegistryValue)->&str { value.as_str().unwrap_or_default() }
fn array(value:&RegistryValue)->&[RegistryValue] { value.as_array().map(Vec::as_slice).unwrap_or_default() }

/// 🧭️ Borrows the registered tool and exact operand boundaries from the public command.
pub struct Arguments<'a> {
    pub tool: &'a str,
    pub cwd: Option<&'a str>,
    pub tail: &'a [String],
    pub light: bool,
    pub capture: bool,
    pub expected: Option<(&'a str, bool)>,
}

/// 📋️ Identifies command ownership, local usage errors, or a runnable tool invocation.
pub enum Invocation<'a> {
    Unclaimed,
    Invalid(Option<&'a str>),
    Ready(Arguments<'a>),
}

/// 🚪️ Projects global selections and parses tool exec without interpreting child operands.
pub fn arguments<'a>(args:&'a [String],env:&dyn Fn(&str)->Option<String>,
    valid_build_options:impl FnOnce(Option<String>,Option<String>)->bool,
) -> Invocation<'a> {
    let split = args.iter().position(|arg| arg == "--").unwrap_or(args.len());
    let mut head = args[..split].iter().map(String::as_str).peekable();
    let mut words = Vec::new();
    let mut tool = env("SEMIO_BUILD_TOOL");
    let mut workers = env("SEMIO_BUILD_WORKERS");
    while let Some(argument) = head.next() {
        let (flag, value) = option(argument);
        match flag {
            "--help" | "-h" if value.is_none() => return Invocation::Unclaimed,
            "--service" => return Invocation::Unclaimed,
            "--tool" | "--workers" | "--language" => {
                let Some(value) = value.or_else(|| head.next_if(|word| !word.starts_with('-'))) else {
                    return Invocation::Unclaimed;
                };
                match flag {
                    "--tool" => tool = Some(value.into()),
                    "--workers" => workers = Some(value.into()),
                    _ => {}
                }
            }
            _ => words.push(argument),
        }
    }
    let ["tools", "exec", operands @ ..] = words.as_slice() else { return Invocation::Unclaimed; };
    if !valid_build_options(tool, workers) { return Invocation::Unclaimed; }
    match exec_options(operands, args.get(split + 1..).unwrap_or_default()) {
        Err(tool) => Invocation::Invalid(tool),
        Ok(parsed) => Invocation::Ready(parsed),
    }
}

fn option(argument: &str) -> (&str, Option<&str>) {
    argument.split_once('=').map_or((argument, None), |(key, value)| (key, Some(value)))
}

fn exec_options<'a>(head: &[&'a str], tail: &'a [String]) -> Result<Arguments<'a>, Option<&'a str>> {
    let mut words = head.iter().copied();
    let (mut tool, mut cwd, mut probe, mut probe_line) = (None, None, None, None);
    let (mut capture, mut light) = (false, false);
    while let Some(word) = words.next() {
        let (flag, value) = option(word);
        let slot = match flag {
            "--capture-tool-v1" if value.is_none() => { capture = true; continue; }
            "--light" if value.is_none() => { light = true; continue; }
            "--cwd" => &mut cwd,
            "--expect-tool-probe" => &mut probe,
            "--expect-tool-probe-line" => &mut probe_line,
            _ if !word.starts_with('-') && tool.is_none() => { tool = Some(word); continue; }
            _ => return Err(None),
        };
        if slot.is_some() { return Err(None); }
        *slot = Some(value.or_else(|| words.next()).ok_or(None)?);
    }
    let tool = tool.ok_or(None)?;
    let expected = probe.map(|value| (value, false)).or_else(|| probe_line.map(|value| (value, true)));
    if capture && light || probe.is_some() && probe_line.is_some()
        || expected.is_some_and(|(value, _)| !capture || !crate::tool_capture::valid_probe(value)) {
        return Err(Some(tool));
    }
    Ok(Arguments { tool, cwd, tail, light, capture, expected })
}

#[cfg(test)]
#[path = "🧪️tests/arguments.rs"]
mod tests;

/// 🥟️ Checks that Bun's direct invocation cannot escape its registered script or build scope.
pub fn direct_bun_command(command:&str,arguments:&[String],script_index:impl FnOnce(&[String])->Option<usize>)->bool{
    match arguments.first().map(String::as_str) {
        Some("--version" | "-v" | "--revision") => true,
        Some("-e" | "--eval" | "-p" | "--print") => command == "bun" && arguments.get(2..).is_some_and(|tail| {
            tail.iter().take_while(|word| word.as_str() != "--").all(|word| !word.starts_with('-'))
        }),
        None => command == "bun",
        Some("build") => command == "bun",
        Some(operand) => command == "bun" && !operand.starts_with('-')
            && script_index(arguments) == Some(0),
    }
}

/// 🪪️ Returns the tool command spelling independent of its path and executable suffix.
pub fn command_name(command: &str) -> &str {
    let name = command.rsplit(['/', '\\']).next().unwrap_or_default();
    name.rsplit_once('.').filter(|(_, suffix)| matches!(suffix.to_ascii_lowercase().as_str(), "exe" | "cmd" | "bat"))
        .map_or(name, |(stem, _)| stem)
}

/// 📚️ Resolves the exact registered tool id before falling back to its command alias.
pub fn owner<'a>(registry: &'a RegistryValue, name: &str, exact: bool) -> Option<&'a RegistryValue> {
    let tools = array(&registry["tools"]);
    exact.then(|| tools.iter().find(|entry| entry["id"] == name)).flatten()
        .or_else(|| tools.iter().find(|entry| array(&entry["commands"]).iter().any(|command| command == name)))
}

fn delegated_rustup(args: &[String]) -> Option<usize> {
    let mut words = args.iter().map(String::as_str).enumerate();
    let (_, verb) = words.find(|(_, word)| !matches!(*word, "--verbose" | "-v" | "--quiet" | "-q"))?;
    if verb != "run" { return None; }
    let mut operands = words.filter(|(_, word)| !matches!(*word, "--install" | "--"));
    if operands.next()?.1.is_empty() { return None; }
    operands.next().map(|(index, _)| index)
}

fn effective_command<'a>(registry: &'a RegistryValue, entry: &'a RegistryValue, command: &'a str, args: &'a [String])
    -> (&'a RegistryValue, &'a str, &'a [String]) {
    if command == "rustup" {
        if let Some(index) = delegated_rustup(args) {
            let name = command_name(&args[index]);
            if let Some(delegated) = owner(registry, name, false) { return (delegated, name, &args[index+1..]); }
        }
    }
    (entry, command, args)
}

/// 🦀 Isolates Cargo operands after a direct invocation or registered rustup delegation.
pub fn cargo_operands<'a>(registry: &'a RegistryValue, entry: &'a RegistryValue, command: &'a str, args: &'a [String]) -> Option<&'a [String]> {
    let (owner, tool, words) = effective_command(registry, entry, command, args);
    (owner["id"] == "cargo" && tool == "cargo").then_some(words)
}

/// 🎯️ The first capacity rule whose command and argument prefix open the invocation.
fn rule_of<'a>(capacity: &'a RegistryValue, command: &str, args: &[String]) -> Option<&'a RegistryValue> {
    array(&capacity["rules"]).iter().find(|rule| {
        rule["command"] == command && rule["argumentsPrefix"].as_array().is_some_and(|prefix| {
            (rule["exactArguments"] != true || prefix.len() == args.len())
                && prefix.len() <= args.len()
                && prefix.iter().zip(args).all(|(expected, actual)| expected == actual.as_str())
        })
    })
}

/// 🪶️ Applies the existing light and unmetered tool ownership rules; a light run of a `lightExempt` identity query (`cargo --version`, `rustc -vV`) is unmetered too, because it must never queue behind the build that asks it.
pub fn admitted_here(registry: &RegistryValue, entry: &RegistryValue, command: &str, args: &[String], platform: &str, light: bool) -> bool {
    if platform == "win32" && (entry["id"] == "cc" || entry["id"] == "cargo" && command == "rustc") { return false; }
    if !light { return command != "rustup" && entry["capacity"]["mode"] == "none"; }
    let (owner, command, args) = effective_command(registry, entry, command, args);
    matches!(text(&owner["capacity"]["mode"]), "none" | "inherit")
        || rule_of(&owner["capacity"], command, args).is_some_and(|rule| rule["lightExempt"] == true)
}

/// 🚦 Resolves the first matching command rule or the registered owner’s ordinary admission request; Cargo lock resolution is a bounded query, a light one only when frozen.
pub fn declared_request<'a>(registry:&'a RegistryValue,entry:&'a RegistryValue,command:&'a str,args:&'a [String],light:bool)->Option<(&'a str,&'a str)> {
    let contract=&*ROUTE;
    let (effective, command, args) = effective_command(registry, entry, command, args);
    let capacity=&effective["capacity"];
    if !(capacity["mode"] == contract["mode"] || !light && capacity["mode"] == contract["heavyMode"]) { return None; }
    if entry["id"] == "rustup" && effective["id"] == "bun" { return None; }
    let selected=rule_of(capacity,command,args).unwrap_or(capacity);
    if command == "cargo" && selected["operation"] == "cargo" && if light { cargo::frozen_lock_query(args) } else { cargo::lock_resolution(args) } {
        return Some(("tool-query", "script"));
    }
    Some((selected["operation"].as_str().unwrap_or(text(&contract["defaultOperation"])),
          selected["kind"].as_str().unwrap_or(text(&contract["defaultKind"]))))
}

pub fn wildcard(pattern: &str, name: &str, windows: bool) -> bool {
    let (pattern, name) = if windows { (pattern.to_uppercase(), name.to_uppercase()) } else { (pattern.into(), name.into()) };
    let mut parts = pattern.split('*');
    let Some(mut middle) = name.strip_prefix(parts.next().unwrap_or_default()) else { return false };
    let Some(last) = parts.next_back() else { return middle.is_empty() };
    let Some(without_suffix) = middle.strip_suffix(last) else { return false };
    middle = without_suffix;
    parts.all(|part| {
        let Some(index) = middle.find(part) else { return false };
        middle = &middle[index + part.len()..];
        true
    })
}

pub fn variable_name(name: &str, windows: bool) -> String {
    if windows { name.to_ascii_uppercase() } else { name.into() }
}

pub fn canonical_environment(ambient: BTreeMap<String, OsString>, windows: bool) -> BTreeMap<String, OsString> {
    if !windows { return ambient; }
    let mut variables = BTreeMap::new();
    for (name, value) in ambient { variables.entry(variable_name(&name, windows)).or_insert(value); }
    variables
}

pub fn environment(registry: &RegistryValue, entry: &RegistryValue, ambient: BTreeMap<String, OsString>, root: &Path, windows: bool) -> BTreeMap<String, OsString> {
    let rules = &entry["environment"];
    let matching = |list: &RegistryValue, name: &str| array(list).iter().any(|pattern| wildcard(text(pattern), name, windows));
    let mut allowed = canonical_environment(ambient, windows);
    allowed.retain(|name, _| {
        !matching(&registry["environment"]["deny"], name) && !matching(&rules["deny"], name)
            && (rules["mode"] != "allowlist" || matching(&registry["environment"]["base"], name) || matching(&rules["pass"], name))
    });
    if let Some(set) = rules["set"].as_object() {
        allowed.extend(canonical_environment(set.iter().map(|(name, value)| (name.clone(), text(value).into())).collect(), windows));
    }
    for name in array(&rules["rootVariables"]) { allowed.insert(variable_name(text(name), windows), root.as_os_str().into()); }
    if let Some(cache) = rules["cacheDirectories"].as_object() {
        for (name, segments) in cache {
            allowed.entry(variable_name(name, windows)).or_insert_with(|| root.join(".🧬semio/🦑️repo/⚡️cache").join(array(segments).iter().map(text).collect::<PathBuf>()).into_os_string());
        }
    }
    allowed.insert("SEMIO_TOOL_RUN".into(), text(&entry["id"]).into());
    allowed
}

