//! 🧩 Decides whether an installed toolchain holds what its row declares: programs that run, and the components and targets its manifest pins.

use serde_json::Value;

/// 🔬 What one query of the manager answered; `exit` is `None` when it could not run.
#[derive(Clone, Default)]
pub struct Answer {
    pub exit: Option<i32>,
    pub output: String,
}

/// 📥 The answers of every query of one completeness check, programs in the order of the row.
pub struct Answers {
    pub programs: Vec<Answer>,
    pub components: Answer,
    pub targets: Answer,
}

/// 🛰 The child arguments of every query of one completeness check.
pub struct Queries {
    pub programs: Vec<Vec<String>>,
    pub components: Vec<String>,
    pub targets: Vec<String>,
}

fn fill(template: &str, pin: &str, program: &str) -> String {
    template.replace("{pin}", pin).replace("{program}", program)
}

fn words(spec: &Value, key: &str) -> Vec<String> {
    spec[key].as_array().map(|items| items.iter().filter_map(|item| item.as_str().map(str::to_owned)).collect()).unwrap_or_default()
}

/// 🛰 Expands the queries of the row for a pinned toolchain.
pub fn queries(spec: &Value, pin: &str) -> Queries {
    let expand = |key: &str, program: &str| words(spec, key).iter().map(|argument| fill(argument, pin, program)).collect::<Vec<_>>();
    Queries {
        programs: words(spec, "programs").iter().map(|program| expand("run", program)).collect(),
        components: expand("components", ""),
        targets: expand("targets", ""),
    }
}

fn strip(line: &str) -> &str {
    let mut quote = None;
    for (index, character) in line.char_indices() {
        match quote {
            Some(open) => if character == open { quote = None; },
            None if character == '"' || character == '\'' => quote = Some(character),
            None if character == '#' => return &line[..index],
            None => {}
        }
    }
    line
}

fn strings(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find(['"', '\'']) {
        let open = rest[start..].chars().next().unwrap_or('"');
        let tail = &rest[start + 1..];
        let Some(end) = tail.find(open) else { break };
        found.push(tail[..end].to_owned());
        rest = &tail[end + 1..];
    }
    found
}

fn lines(text: &str) -> impl Iterator<Item = &str> {
    text.split(['\n', '\r'])
}

/// 📖 Reads the `components` and `targets` arrays of the `[toolchain]` table of a rust-toolchain.toml.
pub fn requirements(manifest: &str) -> (Vec<String>, Vec<String>) {
    let (mut components, mut targets) = (Vec::new(), Vec::new());
    let rows = lines(manifest).collect::<Vec<_>>();
    let mut table = String::new();
    let mut index = 0;
    while index < rows.len() {
        let line = strip(rows[index]).trim();
        index += 1;
        if line.starts_with('[') {
            table = line.trim_start_matches('[').trim_end_matches(']').trim().to_owned();
            continue;
        }
        let Some((key, value)) = line.split_once('=') else { continue };
        let key = key.trim();
        let Some(value) = value.trim_start().strip_prefix('[') else { continue };
        if table != "toolchain" || !matches!(key, "components" | "targets") { continue; }
        let mut body = value.to_owned();
        while !body.contains(']') && index < rows.len() {
            body.push('\n');
            body.push_str(strip(rows[index]));
            index += 1;
        }
        let list = strings(body.find(']').map_or(body.as_str(), |end| &body[..end]));
        if key == "components" { components = list; } else { targets = list; }
    }
    (components, targets)
}

fn listed(answer: &Answer) -> Vec<&str> {
    if answer.exit == Some(0) { lines(&answer.output).map(str::trim).filter(|line| !line.is_empty()).collect() } else { Vec::new() }
}

fn runs(banner: &str, answer: &Answer) -> bool {
    answer.exit == Some(0) && lines(&answer.output).any(|line| line.strip_prefix(banner).and_then(|tail| tail.chars().next()).is_some_and(|first| first.is_ascii_digit()))
}

/// 🩺 Names what an installed toolchain lacks (`program:`, `component:` and `target:` entries); empty when it is complete.
pub fn missing(spec: &Value, manifest: &str, answers: &Answers) -> Vec<String> {
    let mut missing = Vec::new();
    let (components, targets) = requirements(manifest);
    let installed_targets = listed(&answers.targets);
    let installed = listed(&answers.components);
    let banner = spec["banner"].as_str().unwrap_or_default();
    for (program, answer) in words(spec, "programs").iter().zip(&answers.programs) {
        if !runs(&banner.replace("{program}", program), answer) { missing.push(format!("program:{program}")); }
    }
    for name in components {
        let alias = spec["aliases"][name.as_str()].as_str();
        let found = std::iter::once(name.as_str()).chain(alias).any(|candidate| installed.iter().any(|line| {
            *line == candidate || installed_targets.iter().any(|target| line.strip_prefix(candidate).and_then(|tail| tail.strip_prefix('-')) == Some(*target))
        }));
        if !found { missing.push(format!("component:{name}")); }
    }
    for name in targets {
        if !installed_targets.iter().any(|target| *target == name) { missing.push(format!("target:{name}")); }
    }
    missing
}
