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

/// 🚪️ Selects only the supported tool exec grammar and leaves child operands literal.
pub fn arguments<'a>(args:&'a [String],env:&dyn Fn(&str)->Option<String>,
    valid_build_options:impl FnOnce(Option<String>,Option<String>)->bool,
) -> Option<Arguments<'a>> {
    let split = args.iter().position(|arg| arg == "--").unwrap_or(args.len());
    let mut head = args[..split].iter().map(String::as_str);
    let mut words = Vec::new();
    let mut light = false;
    let mut capture = false;
    let mut expected = None;
    let mut cwd = None;
    let mut tool = env("SEMIO_BUILD_TOOL");
    let mut workers = env("SEMIO_BUILD_WORKERS");
    while let Some(argument) = head.next() {
        let (flag, value) = argument.split_once('=').map_or((argument, None), |(key, value)| (key, Some(value)));
        match flag {
            "--capture-tool-v1" if words.starts_with(&["tools", "exec"]) && value.is_none() => capture = true,
            "--expect-tool-probe" | "--expect-tool-probe-line" if words.starts_with(&["tools", "exec"]) && expected.is_none() => {
                let probe = value.or_else(|| (words.len() == 3).then(|| head.next()).flatten())?;
                expected = Some((probe, flag == "--expect-tool-probe-line"));
            }
            "--light" if words.starts_with(&["tools", "exec"]) && value.is_none() => light = true,
            "--cwd" if words.starts_with(&["tools", "exec"]) && cwd.is_none() => cwd = Some(value.or_else(|| head.next())?),
            "--tool" => tool = Some(value.or_else(|| head.next())?.into()),
            "--workers" => workers = Some(value.or_else(|| head.next())?.into()),
            "--lang" => { value.or_else(|| head.next())?; }
            word if !word.starts_with('-') => words.push(argument),
            _ => return None,
        }
    }
    let ["tools", "exec", name] = words.as_slice() else { return None };
    if !valid_build_options(tool, workers) || capture && light
        || expected.is_some_and(|(probe, _)| !capture || !crate::tool_capture::valid_probe(probe)) { return None; }
    Some(Arguments { tool: name, cwd, tail: args.get(split + 1..).unwrap_or_default(), light, capture, expected })
}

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

/// 🪶️ Applies the existing light and unmetered tool ownership rules.
pub fn admitted_here(registry: &RegistryValue, entry: &RegistryValue, command: &str, args: &[String], platform: &str, light: bool) -> bool {
    if platform == "win32" && (entry["id"] == "cc" || entry["id"] == "cargo" && command == "rustc") { return false; }
    if !light { return command != "rustup" && entry["capacity"]["mode"] == "none"; }
    let (owner, _, _) = effective_command(registry, entry, command, args);
    matches!(text(&owner["capacity"]["mode"]), "none" | "inherit")
}

/// 🚦 Resolves the first matching command rule or the registered owner’s ordinary admission request.
pub fn declared_request<'a>(registry:&'a RegistryValue,entry:&'a RegistryValue,command:&'a str,args:&'a [String],light:bool)->Option<(&'a str,&'a str)> {
    let contract=&*ROUTE;
    let (effective, command, args) = effective_command(registry, entry, command, args);
    let capacity=&effective["capacity"];
    if !(capacity["mode"] == contract["mode"] || !light && capacity["mode"] == contract["heavyMode"]) { return None; }
    if entry["id"] == "rustup" && effective["id"] == "bun" { return None; }
    let selected=array(&capacity["rules"]).iter().find(|rule| {
        rule["command"]==command && rule["argumentsPrefix"].as_array().is_some_and(|prefix| {
            prefix.len()<=args.len() && prefix.iter().zip(args).all(|(expected,actual)|expected==actual.as_str())
        })
    }).unwrap_or(capacity);
    if light && command == "cargo" && selected["operation"] == "cargo" && cargo::frozen_lock_query(args) {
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

