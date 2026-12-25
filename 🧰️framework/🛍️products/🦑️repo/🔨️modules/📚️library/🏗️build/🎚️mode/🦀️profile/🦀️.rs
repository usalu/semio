//! 🎚️ The cargo profile policy of a build mode: renders the `--config profile.<mode>.*` selectors a cargo invocation needs, schema-driven from the authored profile policy, and builds the profile and build-dir arguments around them.
//! @see 🧬️schema/🔣️.json (settings, producers, lean links and capacities)
//! @see 📋️constraints/🔣️.json (authored package constraints per workspace owner)
//! @see 🧪️tests/🦀️rust/🧫️fixtures/🔣️.json (vectors recorded from the TypeScript profile policy)

use semio_framework_io_ordered_json::Json;
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use std::cmp::Ordering;
use std::path::Path;
use std::sync::OnceLock;

pub use semio_framework_io_ordered_json::Json as Value;

const PROFILE: &str = include_str!("🧬️schema/🔣️.json");
const CONSTRAINTS: &str = include_str!("📋️constraints/🔣️.json");
const CONSTRAINTS_SCHEMA: &str = include_str!("📋️constraints/🧬️schema/🔣️.json");
const BROWSER: &str = include_str!("../../../../../../../🔨️modules/🖱️ui/🖌️render/🏗️build/🕸️browser/🔣️.json");
const CARGO: &str = include_str!("../../../../../../../🔨️modules/🏃️process/🏗️build/🎚️mode/⚙️cargo/🧬️schema/🔣️.json");
const CLOSED_INPUTS: &str = "Closed Cargo profile policy inputs required";
const CLOSED_SETTINGS: &str = "Closed authored target and host settings required";
/// 🏷️ The profile cargo builds when none is named.
pub const IMPLICIT_PROFILE: &str = "dev";
const SELECTOR_DATA: &str = "invalid process.build.exact-finite-cargo-profile-selector-data-required {}";

/// 🏗️ Whether a workspace is the repository itself, whose authored package constraints apply, or an isolated one that has none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind { Repository, Isolated }

impl Kind { fn wire(self) -> &'static str { match self { Kind::Repository => "repository", Kind::Isolated => "isolated" } } }

/// 📥️ One producer intent: what is built for which target; DATA that grants no compiler authority.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request { pub mode: String, pub target: String, pub producer: String, pub operation: String, pub compositions: Option<Vec<String>>, pub selected_manifest: Option<String> }

impl Request {
    pub fn new(mode: &str, target: &str, producer: &str, operation: &str) -> Self { Self { mode: mode.into(), target: target.into(), producer: producer.into(), operation: operation.into(), compositions: None, selected_manifest: None } }
    pub fn with_compositions(mut self, names: impl IntoIterator<Item = impl Into<String>>) -> Self { self.compositions = Some(names.into_iter().map(Into::into).collect()); self }
    pub fn with_manifest(mut self, manifest: &str) -> Self { self.selected_manifest = Some(manifest.into()); self }
    pub fn to_json(&self) -> Json {
        Json::obj().with("version", Json::int(1)).with("mode", Json::str(&self.mode)).with("target", Json::str(&self.target)).with("producer", Json::str(&self.producer)).with("operation", Json::str(&self.operation))
            .with_some("compositions", self.compositions.as_ref().map(|names| Json::arr(names.iter().map(Json::str)))).with_some("selectedManifest", self.selected_manifest.as_ref().map(Json::str))
    }
    fn read(value: &Json) -> Self {
        let text = |key: &str| value.get(key).and_then(Json::as_str).unwrap_or_default().to_owned();
        Self { mode: text("mode"), target: text("target"), producer: text("producer"), operation: text("operation"), compositions: value.get("compositions").map(|names| { let mut names: Vec<String> = names.as_array().iter().filter_map(Json::as_str).map(str::to_owned).collect(); names.sort_by(|a, b| compare(a, b)); names }), selected_manifest: value.get("selectedManifest").and_then(Json::as_str).map(str::to_owned) }
    }
}

/// 🎛️ The authored settings of one role: optimization, debug info, codegen units, incrementality and, for a target, link time optimization.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings { pub opt_level: String, pub debug: i64, pub codegen_units: i64, pub incremental: bool, pub lto: Option<Json> }

/// 🧾️ The selectors of one request with the facts they derive from.
#[derive(Clone, Debug, PartialEq)]
pub struct Rendered { pub selectors: Vec<String>, pub profile: String, pub role: String, pub target: Settings, pub host: Settings, pub package_overrides: Vec<(String, String)> }

struct Constraint { package: String, opt_level: String, origin: String }

struct Checks { request: OwnedJsonSchemaValidator, manifest: OwnedJsonSchemaValidator, settings: OwnedJsonSchemaValidator, host: OwnedJsonSchemaValidator, arguments: OwnedJsonSchemaValidator, selectors: OwnedJsonSchemaValidator, invocation: OwnedJsonSchemaValidator }

struct Policy { protocol: Json, checks: Checks, owners: Vec<(String, Vec<Constraint>)>, browser: Vec<String>, cargo: Json }

fn compare(left: &str, right: &str) -> Ordering { left.encode_utf16().cmp(right.encode_utf16()) }

fn definition(schema: &Json, name: &str) -> Result<OwnedJsonSchemaValidator, String> {
    let root = Json::obj().with("definitions", schema.get("definitions").cloned().unwrap_or_else(Json::obj)).with("allOf", Json::arr([Json::obj().with("$ref", Json::str(format!("#/definitions/{name}")))]));
    OwnedJsonSchemaValidator::compile(&root.compact()).map_err(|error| format!("{name}: {error}"))
}

fn number(value: &Json, key: &str) -> usize { value.get(key).and_then(Json::as_f64).unwrap_or(0.0) as usize }

fn load() -> Result<Policy, String> {
    let schema = Json::parse(PROFILE).ok_or("profile schema")?;
    let protocol = schema.get("definitions").and_then(|d| d.get("PolicyProtocol")).and_then(|p| p.get("const")).cloned().ok_or("profile protocol")?;
    let cargo_schema = Json::parse(CARGO).ok_or("cargo schema")?;
    let cargo = cargo_schema.get("definitions").and_then(|d| d.get("Protocol")).and_then(|p| p.get("const")).cloned().ok_or("cargo protocol")?;
    let checks = Checks { request: definition(&schema, "PolicyRequest")?, manifest: definition(&schema, "ManifestInput")?, settings: definition(&schema, "Settings")?, host: definition(&schema, "HostSettings")?, arguments: definition(&cargo_schema, "Arguments")?, selectors: definition(&cargo_schema, "Selectors")?, invocation: definition(&cargo_schema, "Invocation")? };
    let data = Json::parse(CONSTRAINTS).ok_or("constraints")?;
    let constraint_schema = Json::parse(CONSTRAINTS_SCHEMA).ok_or("constraints schema")?;
    let rules = constraint_schema.get("definitions").and_then(|d| d.get("Protocol")).and_then(|p| p.get("const")).ok_or("constraints protocol")?;
    if data.compact().len() > number(rules, "maximumPolicyBytes") || !OwnedJsonSchemaValidator::compile(CONSTRAINTS_SCHEMA).map_err(|e| e.to_string())?.is_valid_json(&data.compact()) { return Err("Closed bounded canonical Cargo profile constraints required".into()); }
    let groups = data.get("groups").ok_or("groups")?;
    let mut owners = Vec::new();
    for (owner, group) in data.get("owners").map(Json::entries).unwrap_or_default() {
        let selected = groups.get(group.as_str().unwrap_or_default()).ok_or("group")?;
        let mut rows: Vec<Constraint> = Vec::new();
        for origin in ["native", "wasm"] {
            for row in selected.get(origin).map(Json::as_array).unwrap_or_default() {
                let package = row.get("package").and_then(Json::as_str).unwrap_or_default().to_owned();
                if rows.iter().any(|seen| seen.origin == origin && seen.package == package) { return Err("Unique canonical Cargo package constraint required".into()); }
                rows.push(Constraint { package, opt_level: row.get("optLevel").and_then(Json::as_str).unwrap_or_default().to_owned(), origin: origin.to_owned() });
            }
        }
        if rows.len() > number(rules, "maximumPackageRows") { return Err("Canonical Cargo profile constraint capacity exceeded".into()); }
        owners.push((owner.clone(), rows));
    }
    let browser = Json::parse(BROWSER).and_then(|json| json.get("hotPackages").cloned()).map(|rows| rows.as_array().iter().filter_map(Json::as_str).map(str::to_owned).collect()).ok_or("browser packages")?;
    Ok(Policy { protocol, checks, owners, browser, cargo })
}

fn policy() -> Result<&'static Policy, String> {
    static POLICY: OnceLock<Result<Policy, String>> = OnceLock::new();
    POLICY.get_or_init(load).as_ref().map_err(Clone::clone)
}

fn settings_of(value: &Json) -> Settings {
    Settings { opt_level: value.get("optLevel").and_then(Json::as_str).unwrap_or_default().to_owned(), debug: value.get("debug").and_then(Json::as_f64).unwrap_or(0.0) as i64, codegen_units: value.get("codegenUnits").and_then(Json::as_f64).unwrap_or(0.0) as i64, incremental: value.get("incremental").and_then(Json::as_bool).unwrap_or(false), lto: value.get("lto").cloned() }
}

fn names(value: Option<&Json>) -> Vec<String> { value.map(|rows| rows.as_array().iter().filter_map(Json::as_str).map(str::to_owned).collect()).unwrap_or_default() }

/// 🪶 Whether a component links lean: the authored default of its mode, flipped only by a listed exception.
pub fn uses_lean_component_profile(mode: &str, name: &str) -> Result<bool, String> {
    let links = policy()?.protocol.get("componentLinks").and_then(|all| all.get(mode)).ok_or_else(|| "Closed Cargo profile policy inputs required".to_owned())?;
    let listed = match links.get("thin") { Some(thin) => thin.as_array().iter().filter_map(|row| row.get("package").and_then(Json::as_str)).any(|package| package == name), None => names(links.get("lean")).iter().any(|lean| lean == name) };
    Ok(if links.get("default").and_then(Json::as_str) == Some("lean") { !listed } else { listed })
}

fn role_of(request: &Request, policy: &Policy) -> String {
    if request.producer == "artifact" && request.target == "wasm32-wasip2" { "component".into() } else if request.producer == "artifact" && request.target == "wasm32-unknown-unknown" { "browser".into() } else { policy.protocol.get("producers").and_then(|rows| rows.get(&request.producer)).and_then(Json::as_str).unwrap_or_default().to_owned() }
}

fn target_key(policy: &Policy, request: &Request, role: &str, kind: Kind) -> Result<String, String> {
    let wasm = role == "component" || role == "browser";
    let target_role = if role == "component" && request.mode == "prototype" { "component" } else if role == "descriptor" { "descriptor" } else if wasm { "wasm" } else { "native" };
    let mut lean = role == "component";
    if lean { if let Some(names) = &request.compositions { for name in names { if !uses_lean_component_profile(&request.mode, name)? { lean = false; break; } } } else { lean = false; } }
    let manifests = match request.producer.as_str() { "browser-module" => names(policy.protocol.get("browserLeanManifests")), "browser-canvas" => names(policy.protocol.get("browserLeanCanvasManifests")), _ => Vec::new() };
    let browser_lean = kind == Kind::Repository && request.mode == "release" && request.operation == "build" && request.target == "wasm32-unknown-unknown" && request.compositions.is_none() && request.selected_manifest.as_ref().is_some_and(|manifest| manifests.contains(manifest));
    Ok(if lean || browser_lean { "component-lean".into() } else { format!("{}-{target_role}", request.mode) })
}

/// 🏷️ Forecasts the artifact link time optimization of a mode, target and composition set without issuing configuration.
pub fn artifact_profile_lto(mode: &str, target: &str, compositions: &[String]) -> Result<Json, String> {
    let policy = policy()?;
    let request = Request { mode: mode.into(), target: target.into(), producer: "artifact".into(), operation: "build".into(), compositions: Some(compositions.to_vec()), selected_manifest: None };
    let key = target_key(policy, &request, &role_of(&request, policy), Kind::Repository)?;
    let settings = policy.protocol.get("settings").and_then(|all| all.get(&key)).ok_or("Closed authored target settings required")?;
    if !policy.checks.settings.is_valid_json(&settings.compact()) { return Err("Closed authored target settings required".into()); }
    Ok(settings.get("lto").cloned().unwrap_or(Json::Null))
}

/// 🧾️ Emits the bounded stable cargo CLI selectors of one request for one workspace; the schema admits the request and the authored policy derives every value.
pub fn render_json(value: &Json, owner: &str, kind: Kind, compute: &[String]) -> Result<Rendered, String> {
    let policy = policy()?;
    let mut input = Json::obj().with("owner", Json::str(owner)).with("kind", Json::str(kind.wire()));
    if !compute.is_empty() { input = input.with("compute", Json::Arr(compute.iter().map(|name| Json::str(name)).collect())); }
    if !policy.checks.request.is_valid_json(&value.compact()) || !policy.checks.manifest.is_valid_json(&input.compact()) { return Err(CLOSED_INPUTS.into()); }
    let request = Request::read(value);
    let authored: &[Constraint] = if kind == Kind::Repository { &policy.owners.iter().find(|(name, _)| name == owner).ok_or("Registered actual Cargo profile workspace owner required")?.1 } else { &[] };
    let role = role_of(&request, policy);
    let wasm = role == "component" || role == "browser";
    let prototype = request.mode == "prototype";
    let mut overrides: Vec<(String, String)> = Vec::new();
    let mut put = |name: &str, level: &str| match overrides.iter_mut().find(|(seen, _)| seen == name) { Some(row) => row.1 = level.to_owned(), None => overrides.push((name.to_owned(), level.to_owned())) };
    for item in authored { if if wasm { item.origin == "wasm" || prototype } else { item.origin == "native" && prototype } { put(&item.package, &item.opt_level); } }
    if request.mode == "release" && role == "component" { for name in compute { put(name, "3"); } }
    if prototype && request.producer == "browser-canvas" { for name in &policy.browser { put(name, "3"); } }
    if overrides.len() > number(&policy.protocol, "maximumPackageRows") { return Err("Combined package constraint capacity exceeded".into()); }
    overrides.sort_by(|a, b| compare(&a.0, &b.0));
    let key = target_key(policy, &request, &role, kind)?;
    let all = policy.protocol.get("settings").ok_or(CLOSED_SETTINGS)?;
    let (settings, host) = (all.get(&key).ok_or(CLOSED_SETTINGS)?, all.get(&format!("{}-host", request.mode)).ok_or(CLOSED_SETTINGS)?);
    let native_repository = request.mode == "release" && role == "native" && request.producer == "artifact" && kind == Kind::Repository;
    let lto_off = native_repository && names(policy.protocol.get("nativeReleaseLtoOffOwners")).iter().any(|name| name == owner);
    let target = if lto_off { Json::Obj(settings.entries().iter().map(|(key, row)| (key.clone(), if key == "lto" { Json::str("off") } else { row.clone() })).collect()) } else { settings.clone() };
    if !policy.checks.settings.is_valid_json(&target.compact()) || !policy.checks.host.is_valid_json(&host.compact()) { return Err(CLOSED_SETTINGS.into()); }
    let (target, host) = (settings_of(&target), settings_of(host));
    let codegen: Vec<(String, i64)> = if native_repository { policy.protocol.get("nativeReleaseCodegenOverrides").map(Json::as_array).unwrap_or_default().iter().filter(|row| row.get("owner").and_then(Json::as_str) == Some(owner)).map(|row| (row.get("package").and_then(Json::as_str).unwrap_or_default().to_owned(), row.get("codegenUnits").and_then(Json::as_f64).unwrap_or(0.0) as i64)).collect() } else { Vec::new() };
    let prefix = format!("profile.{}", request.mode);
    let mut selectors: Vec<String> = Vec::new();
    let mut append = |key: &str, value: Json| selectors.push(format!("{prefix}.{key}={}", value.compact()));
    let level = |text: &str| if text == "s" { Json::str("s") } else { Json::int(text.parse::<i64>().unwrap_or(0)) };
    if prototype { append("inherits", Json::str("dev")); }
    let strip = if role == "component" { "symbols" } else if prototype { "none" } else if wasm { "symbols" } else { "debuginfo" };
    append("opt-level", level(&target.opt_level));
    append("debug", Json::int(target.debug));
    append("codegen-units", Json::int(target.codegen_units));
    append("incremental", Json::Bool(target.incremental));
    append("lto", target.lto.clone().unwrap_or(Json::Null));
    append("debug-assertions", Json::Bool(prototype));
    append("overflow-checks", Json::Bool(prototype));
    append("strip", Json::str(strip));
    append("trim-paths", Json::str("object"));
    append("build-override.opt-level", Json::int(host.opt_level.parse::<i64>().unwrap_or(0)));
    append("build-override.debug", Json::int(host.debug));
    append("build-override.codegen-units", Json::int(host.codegen_units));
    append("build-override.incremental", Json::Bool(host.incremental));
    for (name, optimization) in &overrides { append(&format!("package.{}.opt-level", Json::str(name).compact()), Json::int(optimization.parse::<i64>().unwrap_or(0))); }
    for (name, units) in &codegen { append(&format!("package.{}.codegen-units", Json::str(name).compact()), Json::int(*units)); }
    let serialized = Json::arr(selectors.iter().map(Json::str)).compact().len();
    if selectors.len() > number(&policy.protocol, "maximumSelectors") || selectors.iter().any(|row| row.len() > number(&policy.protocol, "maximumSelectorBytes")) || serialized > number(&policy.protocol, "maximumSerializedBytes") { return Err("Consumed Cargo profile selector capacity exceeded".into()); }
    Ok(Rendered { selectors, profile: request.mode, role, target, host, package_overrides: overrides })
}

/// 🧾️ Emits the selectors of a typed request.
pub fn render(request: &Request, owner: &str, kind: Kind, compute: &[String]) -> Result<Rendered, String> { render_json(&request.to_json(), owner, kind, compute) }

/// 🏷️ The cargo profile a build mode selects.
pub fn cargo_profile(mode: &str) -> Result<&'static str, String> { match mode { "prototype" => Ok("prototype"), "release" => Ok("release"), _ => Err("Build mode must be prototype or release".into()) } }

/// 🧩️ Reads the exact named cargo packages before the program argument delimiter; `None` when the selection is not an exact finite set.
pub fn selected_compositions(args: &[String]) -> Option<Vec<String>> {
    let valid = |name: &str| !name.is_empty() && name.len() <= 128 && name.chars().next().is_some_and(|first| first.is_ascii_alphanumeric()) && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    let mut packages: Vec<String> = Vec::new();
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_str();
        if arg == "--" { break; }
        if arg == "--workspace" || arg == "--all" || arg == "--exclude" || arg.starts_with("--exclude=") { return None; }
        let name = if arg == "--package" || arg == "-p" { index += 1; args.get(index).map(String::as_str) } else if let Some(rest) = arg.strip_prefix("--package=") { Some(rest) } else if let Some(rest) = arg.strip_prefix("-p") { Some(rest) } else { index += 1; continue };
        let name = name.filter(|name| valid(name))?;
        if !packages.iter().any(|seen| seen == name) { packages.push(name.to_owned()); }
        index += 1;
    }
    packages.sort_by(|a, b| compare(a, b));
    (!packages.is_empty()).then_some(packages)
}

fn bound(policy: &Policy, name: &str, german: &str, observed: usize, key: &str) -> Result<(), String> {
    let limit = number(&policy.cargo, key);
    if observed > limit { Err(format!("Cargo profile {name} {observed} exceed the bound {limit}. / Cargo-Profil-{german} {observed} überschreiten die Grenze {limit}.")) } else { Ok(()) }
}

/// 📥️ Inserts finite mode-matched inline selectors into cargo's receiver before the opaque program arguments, one `--config=<selector>` argument per selector.
pub fn append_selector_arguments(args: &[String], mode: &str, selectors: &[String]) -> Result<Vec<String>, String> {
    cargo_profile(mode)?;
    append_profile_selectors(args, mode, selectors)
}

/// 🎚️ The selectors of a mode for the cargo profile its session builds: `prototype` builds cargo's `dev` profile, which already carries what `inherits` would copy, so its selectors move from `profile.prototype.*` to `profile.dev.*` without `inherits`; `release` keeps its own.
pub fn session_selectors(rendered: &Rendered) -> Vec<String> {
    if rendered.profile != "prototype" { return rendered.selectors.clone(); }
    let from = "profile.prototype.";
    rendered.selectors.iter().filter(|row| !row.starts_with("profile.prototype.inherits=")).map(|row| format!("profile.{IMPLICIT_PROFILE}.{}", &row[from.len()..])).collect()
}

/// 📥️ [`append_selector_arguments`] for selectors of the cargo profile `profile` (the rows of [`session_selectors`]).
pub fn append_profile_selectors(args: &[String], profile: &str, selectors: &[String]) -> Result<Vec<String>, String> {
    let policy = policy()?;
    bound(policy, "declared arguments", "deklarierte Argumente", args.len(), "maximumDeclaredArguments")?;
    bound(policy, "selectors", "Selektoren", selectors.len(), "maximumSelectors")?;
    bound(policy, "bytes per argument", "Bytes je Argument", args.iter().chain(selectors).map(String::len).max().unwrap_or(0), "maximumArgumentBytes")?;
    let rows = |values: &[String]| Json::arr(values.iter().map(Json::str)).compact();
    let prefix = format!("profile.{profile}.");
    if !policy.checks.arguments.is_valid_json(&rows(args)) || !policy.checks.selectors.is_valid_json(&rows(selectors)) || selectors.iter().any(|row| !row.starts_with(&prefix)) { return Err(SELECTOR_DATA.into()); }
    let end = args.iter().position(|arg| arg == "--").unwrap_or(args.len());
    let result: Vec<String> = args[..end].iter().cloned().chain(selectors.iter().map(|row| format!("--config={row}"))).chain(args[end..].iter().cloned()).collect();
    bound(policy, "bytes per argument", "Bytes je Argument", result.iter().map(String::len).max().unwrap_or(0), "maximumArgumentBytes")?;
    bound(policy, "invocation arguments", "Aufrufargumente", result.len(), "maximumInvocationArguments")?;
    bound(policy, "serialized bytes", "serialisierte Bytes", rows(&result).len(), "maximumSerializedBytes")?;
    if !policy.checks.invocation.is_valid_json(&rows(&result)) || result.iter().any(|row| row.contains('\0')) { return Err(SELECTOR_DATA.into()); }
    Ok(result)
}

/// 🏷️ The one cargo profile a build names before the compiler arguments, `None` when it names none.
pub fn requested_profile(args: &[String]) -> Result<Option<String>, String> {
    let end = args.iter().position(|arg| arg == "--").unwrap_or(args.len());
    let mut profiles: Vec<String> = Vec::new();
    let mut index = 0;
    while index < end {
        let arg = args[index].as_str();
        if arg == "--release" { profiles.push("release".into()); } else if arg == "--profile" { index += 1; match args[..end].get(index) { Some(value) if !value.is_empty() => profiles.push(value.clone()), _ => return Err("Cargo profile requires a value".into()) } } else if let Some(value) = arg.strip_prefix("--profile=") { profiles.push(value.to_owned()); }
        index += 1;
    }
    if profiles.len() > 1 { return Err("Cargo build declares multiple profiles".into()); }
    Ok(profiles.into_iter().next())
}

/// 🎚️ Declares the exact cargo `profile` before the compiler arguments; cargo's implicit `dev` profile is never spelled, and a conflicting `--release` or `--profile` is refused.
pub fn exact_profile_arguments(args: &[String], profile: &str) -> Result<Vec<String>, String> {
    let requested = requested_profile(args)?.filter(|selected| !selected.is_empty());
    match requested {
        Some(selected) if selected != profile => Err("Cargo profile conflicts with selected build mode".into()),
        Some(_) => Ok(args.to_vec()),
        None if profile == IMPLICIT_PROFILE => Ok(args.to_vec()),
        None => { let end = args.iter().position(|arg| arg == "--").unwrap_or(args.len()); Ok(args[..end].iter().cloned().chain(["--profile".to_owned(), profile.to_owned()]).chain(args[end..].iter().cloned()).collect()) }
    }
}

/// 🎚️ Declares the exact profile of a build mode before the compiler arguments; a conflicting profile is refused.
pub fn profile_arguments(args: &[String], mode: &str) -> Result<Vec<String>, String> { requested_profile(args)?; exact_profile_arguments(args, cargo_profile(mode)?) }

/// ⚙️ Includes an owned cargo configuration and the compiler build directory before the compiler arguments.
pub fn configuration_arguments(args: &[String], configuration: Option<&str>, build_directory: &str) -> Result<Vec<String>, String> {
    if !Path::new(build_directory).is_absolute() || build_directory.contains('\0') { return Err("Compiler build storage must be an absolute path".into()); }
    if configuration.is_some_and(|value| !Path::new(value).is_absolute() || value.contains('\0')) { return Err("Compiler configuration must be an absolute path".into()); }
    let end = args.iter().position(|arg| arg == "--").unwrap_or(args.len());
    let writer = format!("build.build-dir={}", Json::str(build_directory).compact());
    let mut selected: Vec<String> = Vec::new();
    let mut index = 0;
    while index < end {
        let arg = args[index].as_str();
        if arg == "--config" || arg.starts_with("--config=") {
            let value = if arg == "--config" { args[..end].get(index + 1).map(String::as_str) } else { Some(&arg[9..]) };
            let value = value.filter(|value| !value.is_empty()).ok_or("Actual compiler configuration selector required")?;
            if Some(value) == configuration || value.starts_with("build.build-dir=") {
                if Some(value) != configuration && value != writer { return Err("Exact compiler writer configuration required".into()); }
                if arg == "--config" { index += 1; }
                index += 1;
                continue;
            }
        }
        selected.push(arg.to_owned());
        index += 1;
    }
    selected.extend(configuration.into_iter().flat_map(|value| ["--config".to_owned(), value.to_owned()]));
    selected.extend(["--config".to_owned(), writer]);
    selected.extend(args[end..].iter().cloned());
    Ok(selected)
}

/// 🎚️ Declares the exact selected profile, its selectors and the owned compiler configuration of one cargo invocation.
pub fn invocation_arguments(args: &[String], mode: &str, selectors: &[String], configuration: Option<&str>, build_directory: &str) -> Result<Vec<String>, String> {
    configuration_arguments(&append_selector_arguments(&profile_arguments(args, mode)?, mode, selectors)?, configuration, build_directory)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️rust/🦀️.rs"]
mod tests;
