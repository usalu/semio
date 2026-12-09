//! 🎯️ Target normalization and inference of the native producer: the compiled port of the TypeScript target defaults, cache policy, build modes, native input groups and source exclusions, read from the declared schema and the shared workspace policies.
//! @see ./🧬️schema/🔣️.json Targets, the constants of the port
//! @see ../📥️inference/🎯️target-policy/🟨️.mjs targetWithDefaults, targetPolicy and cachedOutputsAdmittedV1, the oracle of the policy vectors
//! @see ../📥️inference/🧱️project-assembly/🟨️.mjs nativeTargetInputsV1, the oracle of the native input vectors
//! @see ../../🎚️mode/🟨️.mjs targetBuildModes, the oracle of the mode vectors

use super::native::{self, Native, Session};
use super::policy::{runtime, schema};
use serde_json::{json, Map, Value};
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::sync::LazyLock;

type Target = Map<String, Value>;

struct Rules {
    executor: String,
    script: String,
    modes: Vec<String>,
    variable: String,
    scheduling: String,
    driver: String,
    heads: Vec<String>,
    replaced: Vec<String>,
    continuous: Vec<String>,
    uncached: Vec<String>,
    uncached_exact: Vec<String>,
    cached_exact: Vec<String>,
    serial: Vec<String>,
    classes: Vec<Value>,
    defaults: Target,
    decisions: Value,
    named: Value,
    commands: Value,
    lock_tool: String,
}

fn list(value: &Value) -> Vec<String> { value.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect() }

static RULES: LazyLock<Rules> = LazyLock::new(|| {
    let t = &schema()["definitions"]["Targets"]["const"];
    let c = &runtime()["caching"];
    Rules {
        executor: t["defaultExecutor"].as_str().expect("default executor").to_owned(), script: t["scriptBasename"].as_str().expect("script basename").to_owned(),
        modes: list(&t["buildModes"]), variable: t["modeVariable"].as_str().expect("mode variable").to_owned(), scheduling: t["schedulingGroup"].as_str().expect("scheduling group").to_owned(),
        driver: t["cargoDriver"].as_str().expect("cargo driver").to_owned(), heads: list(&t["nativeHeads"]), replaced: list(&t["replacedInputs"]),
        continuous: list(&c["continuous"]), uncached: list(&c["uncached"]), uncached_exact: list(&c["uncachedExact"]), cached_exact: list(&c["cachedExact"]), serial: list(&c["serialTargets"]),
        classes: c["targetClasses"].as_array().cloned().unwrap_or_default(), defaults: c["targetDefaults"].as_object().cloned().unwrap_or_default(),
        decisions: runtime()["decisions"].clone(), named: runtime()["build"]["namedInputs"].clone(),
        commands: schema()["definitions"]["Native"]["const"]["commandRecipe"].clone(), lock_tool: schema()["definitions"]["Native"]["const"]["lockTool"].as_str().unwrap_or_default().to_owned(),
    }
});

/// 📜️ The basename of the file that makes a project own its script.
pub fn script_basename() -> &'static str { &RULES.script }

/// 🏗️ The native crate stage of one project: the workspace reader, the interning session and the root of the Cargo package.
pub struct Stage<'a> { pub native: &'a Native<'a>, pub session: &'a RefCell<Session>, pub native_root: &'a str }

/// 👤️ The project that owns the declared targets.
pub struct Owner<'a> { pub name: &'a str, pub root: &'a str, pub workspace: &'a str, pub owns_script: bool, pub native: bool, pub stage: Option<Stage<'a>> }

static SCRIPT: LazyLock<String> = LazyLock::new(|| schema()["definitions"]["Assembly"]["const"]["cargoScript"].as_str().unwrap_or_default().to_owned());

fn is_head(name: &str, head: &str) -> bool { name == head || name.strip_prefix(head).is_some_and(|rest| rest.starts_with('-')) }

fn is_tail(name: &str, tail: &str) -> bool { name == tail || name.strip_suffix(tail).is_some_and(|rest| rest.ends_with('-')) }

fn is_token(name: &str, token: &str) -> bool { is_head(name, token) || is_tail(name, token) || name.contains(&format!("-{token}-")) }

fn one_of(name: &str, tokens: &[&str]) -> bool { tokens.iter().any(|token| is_token(name, token)) }

fn matches_command(name: &str, commands: &[String]) -> bool { commands.iter().any(|command| is_head(name, command)) }

/// 🔤️ The target name without its leading symbols (an emoji prefix), so every name rule reads `🏭️generator-build` exactly as `generator-build`.
pub fn bare_name(name: &str) -> &str { name.trim_start_matches(|character: char| !character.is_ascii_alphanumeric()) }

fn members<'a>(row: &'a Value, key: &str) -> impl Iterator<Item = &'a str> { row[key].as_array().into_iter().flatten().filter_map(Value::as_str) }

fn class_row(bare: &str) -> Option<&'static Value> {
    RULES.classes.iter().find(|row| members(row, "exact").any(|name| name == bare))
        .or_else(|| RULES.classes.iter().find(|row| members(row, "heads").any(|head| is_head(bare, head)) || members(row, "tails").any(|tail| is_tail(bare, tail)) || members(row, "tokens").any(|token| is_token(bare, token))))
}

fn admit(class: &str, reason: &str) -> Result<(String, String), String> {
    if members(&RULES.decisions, class).any(|admitted| admitted == reason) { return Ok((class.to_owned(), reason.to_owned())); }
    Err(format!("cache decision refused: {class}/{reason}"))
}

fn slot<'a>(map: &'a mut Target, key: &str) -> &'a mut Target {
    let entry = map.entry(key).or_insert_with(|| Value::Object(Map::new()));
    if !entry.is_object() { *entry = Value::Object(Map::new()); }
    match entry { Value::Object(inner) => inner, _ => unreachable!() }
}

fn decide(target: &mut Target, class: &str, reason: &str) -> Result<(), String> {
    admit(class, reason)?;
    slot(slot(target, "metadata"), "semio").insert("cache".into(), json!({"version": 1, "class": class, "reason": reason}));
    Ok(())
}

fn semio(target: &Target) -> &Value { target.get("metadata").map_or(&Value::Null, |metadata| &metadata["semio"]) }

fn declared_decision(target: &Target) -> Result<Option<(String, String)>, String> {
    let value = &semio(target)["cache"];
    if value.is_null() { return Ok(None); }
    let record = value.as_object().ok_or("cache decision object")?;
    let decision = admit(value["class"].as_str().unwrap_or_default(), value["reason"].as_str().unwrap_or_default())?;
    if record.len() != 3 || value["version"] != 1 { return Err(format!("cache decision refused: {}/{}", decision.0, decision.1)); }
    Ok(Some(decision))
}

fn uncached_decision(name: &str) -> (&'static str, &'static str) {
    if one_of(name, &["e2e", "live"]) || name == "os" || name == "semio" { return ("live", "drives-running-process"); }
    let diagnostic = ["audit", "bench", "cache-report", "cache-verify", "ci-baseline", "disk-report", "doctor", "perf-baseline", "test-doctor", "test-inventory", "parity"];
    if diagnostic.iter().any(|head| is_head(name, head)) { return ("diagnostic", "measures-environment"); }
    if is_head(name, "publish") || is_head(name, "deploy") { return ("side-effecting", "publishes-remote"); }
    ("side-effecting", "mutates-workspace")
}

fn verifies(target: &Target) -> bool {
    let command = target.get("options").and_then(|options| options["command"].as_str()).unwrap_or_default();
    command.match_indices("verify").any(|(at, word)| {
        let before = command[..at].chars().next_back().is_none_or(|character| character.is_whitespace() || character == '"' || character == '\'');
        let after = command[at + word.len()..].chars().next().is_none_or(|character| character.is_whitespace() || character == '"' || character == '\'');
        before && after
    })
}

fn command_text(target: &Target) -> Option<&str> { target.get("options").and_then(|options| options["command"].as_str()) }

fn with_defaults(mut target: Target, root: &str, owns: bool) -> Result<Target, String> {
    if let Some(command) = target.remove("command") {
        let mut options = match target.remove("options") { None => Map::new(), Some(Value::Object(map)) => map, Some(_) => return Err("options object".into()) };
        if !command.is_string() || options.contains_key("command") || options.contains_key("commands") { return Err("Build command shorthand requires one command form".into()); }
        options.insert("command".into(), command);
        target.insert("options".into(), Value::Object(options));
    }
    let executor = match target.get("executor") { None => RULES.executor.clone(), Some(Value::String(name)) => name.clone(), Some(_) => return Err("executor name".into()) };
    target.insert("executor".into(), json!(executor));
    if executor != RULES.executor || !owns { return Ok(target); }
    let options = match target.remove("options") { None => Map::new(), Some(Value::Object(map)) => map, Some(_) => return Err("options object".into()) };
    let mut merged = Map::new();
    merged.insert("cwd".into(), json!(root));
    merged.extend(options);
    target.insert("options".into(), Value::Object(merged));
    Ok(target)
}

fn policy(name: &str, mut target: Target) -> Result<Target, String> {
    let name = bare_name(name);
    if matches_command(name, &RULES.continuous) {
        target.insert("cache".into(), json!(false));
        target.insert("continuous".into(), json!(true));
        decide(&mut target, "continuous", "serves-until-stopped")?;
        return Ok(target);
    }
    if target.get("cache") == Some(&json!(false)) {
        declared_decision(&target)?;
        let mut result = Map::new();
        result.insert("inputs".into(), json!(["default"]));
        result.insert("outputs".into(), json!([]));
        result.extend(target);
        result.insert("cache".into(), json!(false));
        return Ok(result);
    }
    let exact = RULES.cached_exact.iter().any(|cached| cached == name);
    let uncached = RULES.uncached_exact.iter().any(|row| row == name) || matches_command(name, &RULES.uncached) || (!exact && (one_of(name, &["clean", "gc", "prune", "setup", "fuzz"]) || one_of(name, &["e2e", "live"])));
    if uncached {
        let (class, reason) = uncached_decision(name);
        target.insert("cache".into(), json!(false));
        decide(&mut target, class, reason)?;
        return Ok(target);
    }
    let classed = class_row(name).map(|row| admit(row["decision"]["class"].as_str().unwrap_or_default(), row["decision"]["reason"].as_str().unwrap_or_default())).transpose()?;
    let decision = match declared_decision(&target)? {
        Some(decision) => Some(decision),
        None => match classed { Some(decision) => Some(decision), None if exact || verifies(&target) => Some(admit("deterministic", "check-without-outputs")?), None => None },
    };
    let Some((class, reason)) = decision else {
        target.insert("cache".into(), json!(false));
        decide(&mut target, "unclassified", "no-cache-classification")?;
        return Ok(target);
    };
    decide(&mut target, &class, &reason)?;
    if class != "deterministic" {
        target.insert("cache".into(), json!(false));
        return Ok(target);
    }
    let mut result = Map::new();
    result.insert("inputs".into(), json!(["default", "^default"]));
    result.insert("outputs".into(), json!([]));
    result.extend(target);
    result.insert("cache".into(), json!(true));
    Ok(result)
}

fn distinct(inputs: impl IntoIterator<Item = Value>) -> Vec<Value> {
    let mut seen = BTreeSet::new();
    inputs.into_iter().filter(|input| seen.insert(input.to_string())).collect()
}

/// 🧮️ The inputs of a native target: its source group, the generated inputs and every declared input the broad project groups do not replace.
pub fn native_inputs(runs_tests: bool, generated: &[Value], declared: &[Value]) -> Vec<Value> {
    let group = if runs_tests { "nativeTestSources" } else { "nativeSources" };
    let kept = declared.iter().filter(|input| !input.as_str().is_some_and(|name| RULES.replaced.iter().any(|replaced| replaced == name)));
    distinct([json!(group), json!(format!("^{group}"))].into_iter().chain(generated.iter().cloned()).chain(kept.cloned()))
}

fn mode_of(name: &str) -> Result<&'static str, String> {
    RULES.modes.iter().map(String::as_str).find(|mode| *mode == name).ok_or_else(|| format!("unknown build mode: {name}"))
}

fn fixed_mode(name: &str) -> Option<&'static str> {
    let run = ["prepare", "activate", "serve", "dev", "run", "smoke"].iter().any(|head| is_head(name, head));
    let any = run || ["native-build", "wasm", "build", "mcp"].iter().any(|head| is_head(name, head));
    if any && name.ends_with("-release") { return mode_of("release").ok(); }
    if any && name.ends_with("-prototype") || run && name.ends_with("-dev") || ["dev", "serve", "prepare-e2e", "serve-e2e"].contains(&name) { return mode_of("prototype").ok(); }
    None
}

/// 🏷️ Adds the build mode configurations of a target value.
pub fn build_modes(name: &str, target: Value) -> Result<Value, String> { Ok(Value::Object(with_modes(name, target.as_object().cloned().ok_or("target object")?)?)) }

fn with_modes(name: &str, mut target: Target) -> Result<Target, String> {
    let named = fixed_mode(name);
    let authored = match semio(&target)["buildMode"]["fixed"].as_str() { Some(mode) => Some(mode_of(mode)?), None => None };
    let fallback = match target.get("defaultConfiguration") { None => RULES.modes.first().map(String::as_str).unwrap_or_default(), Some(Value::String(mode)) => mode_of(mode)?, Some(_) => return Err("default configuration name".into()) };
    if let (Some(left), Some(right)) = (named, authored) { if left != right { return Err(format!("Conflicting target build modes: {name}={left}, declared={right}")); } }
    let fixed = named.or(authored);
    let mut configurations = match target.remove("configurations") { None | Some(Value::Null) => Map::new(), Some(Value::Object(map)) => map, Some(_) => return Err("configurations object".into()) };
    let base = target.get("options").and_then(|options| options["env"].as_object()).cloned().unwrap_or_default();
    for mode in &RULES.modes {
        let mut configuration = match configurations.remove(mode) { None | Some(Value::Null) => Map::new(), Some(Value::Object(map)) => map, Some(_) => return Err("build configuration options".into()) };
        let mut env = base.clone();
        if let Some(Value::Object(own)) = configuration.get("env") { env.extend(own.clone()); }
        env.insert(RULES.variable.clone(), json!(mode));
        configuration.insert("env".into(), Value::Object(env));
        configurations.insert(mode.clone(), Value::Object(configuration));
    }
    if target.get("cache") == Some(&json!(true)) {
        let mut inputs = target.get("inputs").and_then(Value::as_array).cloned().unwrap_or_else(|| vec![json!("default"), json!("^default")]);
        if !inputs.iter().any(|input| input["env"] == RULES.variable.as_str()) { inputs.push(json!({"env": RULES.variable})); }
        target.insert("inputs".into(), Value::Array(inputs));
    }
    target.insert("defaultConfiguration".into(), json!(fixed.unwrap_or(fallback)));
    target.insert("configurations".into(), Value::Object(configurations));
    let mut mode = Map::new();
    if let Some(fixed) = fixed { mode.insert("fixed".into(), json!(fixed)); }
    mode.insert("modes".into(), json!(RULES.modes));
    slot(slot(&mut target, "metadata"), "semio").insert("buildMode".into(), Value::Object(mode));
    Ok(target)
}

fn admitted_outputs(mut target: Target) -> Result<Target, String> {
    let meta = semio(&target);
    let replayable = target.get("cache") == Some(&json!(true)) && meta["cache"]["class"] == "deterministic" && meta["cache"]["reason"] == "pure-function-of-inputs";
    let declares = target.get("outputs").and_then(Value::as_array).is_some_and(|outputs| !outputs.is_empty())
        || ["rustBuildIntent", "rustUnitAggregate", "hostPlatformOutputsV1"].iter().any(|key| !meta[key].is_null())
        || meta["execution"]["kind"] == "native" || target.get("executor") == Some(&json!("repo:noop"));
    if !replayable || declares { return Ok(target); }
    target.insert("cache".into(), json!(false));
    decide(&mut target, "side-effecting", "mutates-workspace")?;
    Ok(target)
}

fn alternatives(pattern: &str) -> Vec<String> {
    let Some(open) = pattern.find('{') else { return vec![pattern.to_owned()] };
    let mut depth = 0;
    let mut parts = Vec::new();
    let mut from = open + 1;
    for (at, character) in pattern[open..].char_indices().map(|(at, character)| (at + open, character)) {
        match character {
            '{' => depth += 1,
            ',' if depth == 1 => { parts.push(&pattern[from..at]); from = at + 1; }
            '}' => { depth -= 1; if depth == 0 { parts.push(&pattern[from..at]); return parts.iter().flat_map(|part| alternatives(&format!("{}{part}{}", &pattern[..open], &pattern[at + 1..]))).collect(); } }
            _ => {}
        }
    }
    vec![pattern.to_owned()]
}

fn glob(path: &[char], pattern: &[char]) -> bool {
    match pattern {
        [] => path.is_empty(),
        ['*', '*', '/', rest @ ..] => glob(path, rest) || (0..path.len()).any(|at| path[at] == '/' && glob(&path[at + 1..], rest)),
        ['*', '*', rest @ ..] => (0..=path.len()).any(|at| glob(&path[at..], rest)),
        ['*', rest @ ..] => (0..=path.len()).take_while(|at| *at == 0 || path[*at - 1] != '/').any(|at| glob(&path[at..], rest)),
        ['?', rest @ ..] => path.first().is_some_and(|character| *character != '/') && glob(&path[1..], rest),
        [literal, rest @ ..] => path.first() == Some(literal) && glob(&path[1..], rest),
    }
}

fn selects(path: &str, pattern: &str) -> bool {
    let path: Vec<char> = path.chars().collect();
    alternatives(pattern).iter().any(|alternative| glob(&path, &alternative.chars().collect::<Vec<_>>()))
}

fn patterns(group: &str) -> Vec<String> { members(&RULES.named, group).filter_map(|input| input.strip_prefix("!{workspaceRoot}/")).map(str::to_owned).collect() }

fn conflicts(inputs: &[Value], patterns: &[String], root: &str) -> bool {
    let prefix = if root == "." { String::new() } else { format!("{root}/") };
    inputs.iter().filter_map(Value::as_str).filter(|input| !input.starts_with('^') && !input.starts_with('!') && RULES.named.get(*input).is_none())
        .any(|input| { let shown = input.replace("{projectRoot}/", &prefix).replace("{workspaceRoot}/", ""); patterns.iter().any(|pattern| selects(&shown, pattern)) })
}

fn without_excluded(mut target: Target, group: &str, root: &str) -> Result<Target, String> {
    if RULES.named.get(group).and_then(Value::as_array).is_none() { return Err(format!("target class exclusions name an undeclared input: {group}")); }
    let mut inputs = target.get("inputs").and_then(Value::as_array).cloned().unwrap_or_default();
    if RULES.named.get(&RULES.scheduling).is_some() && !conflicts(&inputs, &patterns(&RULES.scheduling), root) { inputs.push(json!(RULES.scheduling)); }
    if !conflicts(&inputs, &patterns(group), root) { inputs.push(json!(group)); }
    target.insert("inputs".into(), Value::Array(inputs));
    Ok(target)
}

fn is_native(name: &str, kind: Option<&str>, orchestrator: bool, target: &Target, owner: &Owner<'_>) -> bool {
    if kind == Some("source") || orchestrator { return false; }
    kind == Some("native") || owner.native && (RULES.heads.iter().any(|head| is_head(name, head)) || command_text(target).is_some_and(|command| command.contains(&RULES.driver)))
}

fn quoted(text: &str) -> String { Value::String(text.to_owned()).to_string() }

fn wrap_owner_command(key: &str, target: &mut Target, owner: &Owner<'_>, stage: &Stage<'_>, kind: Option<&str>, orchestrator: bool) -> Result<bool, String> {
    if kind == Some("native") && !owner.native { return Err(format!("Native execution contract requires a native project owner: {}:{key}", owner.name)); }
    let command = command_text(target).map(str::to_owned);
    let eligible = kind != Some("source") && !orchestrator && owner.native && target.get("executor") != Some(&json!("repo:noop")) && (kind == Some("native") || command.as_deref().is_some_and(|text| text.contains(&RULES.driver)));
    if !eligible { return Ok(false); }
    let command = command.filter(|text| text.starts_with("repo ")).ok_or_else(|| format!("Cargo owner test requires one script command: {}:{key}", owner.name))?;
    let cwd = target.get("options").and_then(|options| options["cwd"].as_str()).unwrap_or(owner.root).to_owned();
    let bound = native::bind(&command, owner.workspace, &cwd, owner.root)?;
    let manifest = native::manifest_of(stage.native_root);
    let tokens = native::literal_tokens(&bound.command)?;
    let declared = json!({"kind": "native-owner-command", "manifest": manifest, "workingDirectory": cwd, "program": tokens.first().cloned().unwrap_or_default(), "arguments": tokens.iter().skip(1).collect::<Vec<_>>()});
    target.insert("executor".into(), json!("repo:script"));
    let options = slot(target, "options");
    options.insert("ownerArguments".into(), json!(true));
    options.insert("cwd".into(), json!("."));
    options.insert("nativeOwnerCommand".into(), declared);
    options.insert("command".into(), json!(format!("repo {} native owner-command --manifest {} --cwd {} -- {}", quoted(&SCRIPT), quoted(&manifest), quoted(&cwd), bound.command)));
    Ok(true)
}

fn staged_sources(target: &Target, owner: &Owner<'_>, stage: &Stage<'_>, wrapped: bool) -> Result<Vec<Value>, String> {
    let mut session = stage.session.borrow_mut();
    let closure = session.closure_target(&Value::Object(target.clone()));
    let name = session.intern_recipe(json!({"fn": RULES.commands["native"], "target": closure, "projectRoot": owner.root, "fallback": {"fn": RULES.commands["fallback"]}}));
    let mut generated = vec![json!(name)];
    if command_text(target).is_some_and(|text| text.contains(" native cargo metadata ")) { generated.extend([json!("{workspaceRoot}/**/Cargo.toml"), json!("{workspaceRoot}/**/Cargo.lock")]); }
    if wrapped {
        let config = stage.native.nextest(stage.native_root)?;
        if config.starts_with("../") { return Err(format!("Cargo test policy escapes workspace: {}", stage.native_root)); }
        generated.push(json!(format!("{{workspaceRoot}}/{config}")));
    }
    Ok(generated)
}

fn generator_inputs(generated: &[Value], declared: &[Value]) -> Vec<Value> {
    let kept = declared.iter().filter(|input| !input.as_str().is_some_and(|name| RULES.replaced.iter().any(|replaced| replaced == name)));
    distinct(generated.iter().cloned().chain(kept.cloned()))
}

fn staged_lock(target: &mut Target, owner: &Owner<'_>, stage: &Stage<'_>, native: bool) {
    let directory = if stage.native_root == "." { "" } else { stage.native_root };
    if !(native || !semio(target)["componentStoreV1"].is_null()) || !owner.native || !stage.native.cargo(directory).is_some_and(|cargo| cargo.package) { return; }
    let (environment, text) = native::lock(&native::manifest_of(stage.native_root));
    let mut session = stage.session.borrow_mut();
    let tool = session.intern_tool(&RULES.lock_tool);
    session.locks.insert(environment.clone(), text);
    let mut inputs = target.get("inputs").and_then(Value::as_array).cloned().unwrap_or_default();
    inputs.extend([json!(tool), json!({"env": environment})]);
    target.insert("inputs".into(), Value::Array(inputs));
}

fn staged_generic(target: &mut Target, owner: &Owner<'_>, stage: &Stage<'_>) {
    let mut session = stage.session.borrow_mut();
    let closure = session.closure_target(&Value::Object(target.clone()));
    let name = session.intern_recipe(json!({"fn": RULES.commands["generic"], "target": closure, "projectRoot": owner.root}));
    let mut inputs = target.get("inputs").and_then(Value::as_array).cloned().unwrap_or_else(|| vec![json!("default"), json!("^default")]);
    inputs.push(json!(name));
    target.insert("inputs".into(), Value::Array(inputs));
}

/// 🔬️ The faithful inference of one declared target: defaults, cache policy, native inputs, source exclusions, replay admission and build modes exactly as the TypeScript owner assembles them, before the closure-bound cache claim is withdrawn.
pub fn infer(key: &str, value: &Value, owner: &Owner<'_>) -> Result<Value, String> {
    let declared = value.as_object().ok_or("target object")?;
    let mut base = RULES.defaults.get(key).and_then(Value::as_object).cloned().unwrap_or_default();
    base.extend(declared.clone());
    if declared.get("cache") == Some(&json!(false)) && !declared.contains_key("inputs") { base.insert("inputs".into(), json!(["default"])); }
    let mut inherited = with_defaults(base, owner.root, owner.owns_script)?;
    if let Some(cwd) = inherited.get("options").and_then(|options| options["cwd"].as_str()).map(|cwd| cwd.replace("{projectRoot}", owner.root).replace("{workspaceRoot}", owner.workspace)) {
        slot(&mut inherited, "options").insert("cwd".into(), json!(cwd));
    }
    let mut target = policy(key, inherited)?;
    let kind = semio(&target)["execution"]["kind"].as_str().map(str::to_owned);
    let orchestrator = semio(&target)["orchestrator"] == true;
    let wrapped = match &owner.stage { Some(stage) => wrap_owner_command(key, &mut target, owner, stage, kind.as_deref(), orchestrator)?, None => false };
    let native = wrapped || is_native(key, kind.as_deref(), orchestrator, &target, owner);
    let reaches = wrapped || command_text(&target).and_then(|text| native::literal_tokens(text).ok()).is_some_and(|tokens| native::reaches_test_driver(&tokens));
    if native {
        let tests = if kind.as_deref() == Some("native") { semio(&target)["execution"]["scope"] == "test" } else { key.starts_with("test") || owner.stage.is_some() && reaches };
        let authored = target.get("inputs").and_then(Value::as_array).cloned().unwrap_or_default();
        let defaults = if tests && kind.as_deref() != Some("native") { RULES.defaults.get("test").and_then(|row| row["inputs"].as_array()).cloned().unwrap_or_default() } else { Vec::new() };
        let generated = match &owner.stage { Some(stage) => staged_sources(&target, owner, stage, wrapped)?, None => Vec::new() };
        let declared = [defaults, authored].concat();
        let owned = match &owner.stage { Some(stage) => stage.native.generator_targets(owner.name)?.contains(key), None => false };
        let inputs = if owned { generator_inputs(&generated, &declared) } else { native_inputs(tests, &generated, &declared) };
        target.insert("inputs".into(), Value::Array(inputs));
    }
    if let Some(stage) = &owner.stage {
        staged_lock(&mut target, owner, stage, native);
        if !native && target.get("cache") == Some(&json!(true)) { staged_generic(&mut target, owner, stage); }
    }
    if RULES.serial.iter().any(|name| name == key) { target.insert("parallelism".into(), json!(false)); }
    let exclusions = if target.get("cache") == Some(&json!(true)) && target.get("inputs").is_some_and(Value::is_array) && !native && owner.root != "." && semio(&target)["inputPrecision"].is_null() { class_row(bare_name(key)).and_then(|row| row["exclusions"].as_str()) } else { None };
    if let Some(group) = exclusions { target = without_excluded(target, group, owner.root)?; }
    Ok(Value::Object(with_modes(key, admitted_outputs(target)?)?))
}

/// 🛡️ Infers one declared target and withdraws the cache claim of a command whose key needs a command closure the native producer does not compute; the faithful decision stays in `metadata.semio.cache`.
pub fn normalize(key: &str, value: &Value, owner: &Owner<'_>) -> Result<Value, String> {
    let mut target = infer(key, value, owner)?.as_object().cloned().ok_or("target object")?;
    let options = target.get("options");
    let command = options.is_some_and(|options| options["command"].is_string() || !options["commands"].is_null());
    let driver = command_text(&target).is_some_and(|text| text.contains(&RULES.driver)) || semio(&target)["execution"]["kind"] == "native";
    if target.get("cache") == Some(&json!(true)) && command && !driver && owner.stage.is_none() { target.insert("cache".into(), json!(false)); }
    Ok(Value::Object(target))
}
