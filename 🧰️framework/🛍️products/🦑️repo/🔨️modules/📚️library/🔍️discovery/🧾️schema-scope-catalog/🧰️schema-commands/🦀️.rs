//! 🧰️ The `schema generate | check | docs | audit | verify | entries` subcommands: the same output lines, files and exit codes as the TypeScript
//! `SchemaScript`, with progress on stderr and cancellation between files. The registry producer and the report publication stay behind interfaces.
//! @see ../../../🎛️commands/🧬️schema/🦀️.rs

use crate::inventory::{inventory_schema_scopes, Inventory};
use crate::json::{self, Json};
use crate::registry::{load_production_entries, rust_entry_diagnostics, Dump, Producer};
use crate::render::{render_catalog, render_catalog_document, render_check_report};
use crate::taxonomy::Taxonomy;
use crate::{Diagnostic, Log, Stop};
use semio_framework_repo_command_context::Context;
use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};

const MODULE_SCHEMA_DIR: &str = "🧰️framework/🔨️modules/🧬️schema";
const SCHEMA_RUST_CRATE: &str = "semio-framework-schema";

/// 📣️ Publishes one named JSON report behind a tool-independent interface and answers the artifact path it prints.
pub trait ReportSink {
    fn publish(&self, root: &Path, name: &str, bytes: &str) -> Result<String, String>;
}

/// 🏭️ The external services of `verify` and `entries`.
pub struct Services<'a> {
    pub producer: &'a dyn Producer,
    pub reports: &'a dyn ReportSink,
}

fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.subsec_nanos());
    let mut name = path.file_name().map(std::ffi::OsStr::to_os_string).unwrap_or_default();
    name.push(format!(".{}.{nonce:08x}.tmp", std::process::id()));
    let temporary = path.with_file_name(name);
    let written = std::fs::write(&temporary, text).and_then(|()| std::fs::rename(&temporary, path));
    written.map_err(|error| { let _ = std::fs::remove_file(&temporary); error.to_string() })
}

fn read_lossy(path: &Path) -> Option<String> { std::fs::read(path).ok().map(|bytes| String::from_utf8_lossy(&bytes).into_owned()) }

fn sorted_counts(findings: &[&Diagnostic]) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for finding in findings { *counts.entry(finding.code.clone()).or_insert(0) += 1; }
    counts
}

fn byte_sorted(findings: &mut [Diagnostic]) { findings.sort_by(|left, right| left.path.cmp(&right.path).then_with(|| left.code.cmp(&right.code)).then_with(|| left.detail.cmp(&right.detail))); }

fn load(context: &Context<'_>) -> Result<Taxonomy, Stop> { Ok(Taxonomy::load(context.root)?) }

fn inventory(context: &Context<'_>, log: &Log<'_>, taxonomy: &Taxonomy) -> Result<Inventory, Stop> {
    log.line(&context.say("reading the schema modules", "Schema-Module werden gelesen"));
    inventory_schema_scopes(context, log, taxonomy)
}

fn generate(context: &Context<'_>, args: &[String], out: &mut dyn Write, log: &Log<'_>) -> Result<i32, Stop> {
    let taxonomy = load(context)?;
    let inventory = inventory(context, log, &taxonomy)?;
    let rel = taxonomy.resolution.catalog_path.as_str();
    let rendered = render_catalog(&inventory.catalog);
    let absolute = context.root.join(rel);
    let scopes = inventory.catalog.scopes.len();
    if args.iter().any(|argument| argument == "--check") {
        let current = read_lossy(&absolute).unwrap_or_default();
        if current != rendered {
            log.raw(&format!("[schema generate] {}", context.say(format!("{rel} is stale; run repo schema generate."), format!("{rel} ist veraltet; repo schema generate ausführen."))));
            return Ok(1);
        }
        let _ = writeln!(out, "[schema generate] {}", context.say(format!("{rel} is current ({scopes} scopes)."), format!("{rel} ist aktuell ({scopes} Scopes).")));
        return Ok(0);
    }
    write_atomic(&absolute, &rendered)?;
    let diagnostics = inventory.diagnostics.len();
    let _ = writeln!(out, "[schema generate] {rel}: {}", context.say(format!("{scopes} scopes, {diagnostics} diagnostics."), format!("{scopes} Scopes, {diagnostics} Diagnosen.")));
    Ok(0)
}

fn read_catalog(context: &Context<'_>, absolute: &Path) -> Result<(String, Option<Json>), Stop> {
    let Some(mut text) = read_lossy(absolute) else { return Ok((String::new(), None)) };
    for attempt in 0..2 {
        if let Ok(parsed) = json::parse(&text) {
            if parsed.as_record().is_some() { return Ok((text, Some(parsed))); }
        }
        if attempt > 0 { break; }
        for _ in 0..40 {
            if context.stopped() { return Err(Stop::Cancelled); }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        text = read_lossy(absolute).unwrap_or_default();
    }
    Ok((text, None))
}

/// 🔠️ The shared diagnostic-code table, read from the test domain's contract source the TypeScript command imports.
pub fn shared_diagnostic_codes(context: &Context<'_>, taxonomy: &Taxonomy) -> Result<Vec<String>, Stop> {
    let domain = taxonomy.test_domain_path.as_deref().filter(|path| !path.is_empty()).ok_or_else(|| Stop::Failed("[schema test] the taxonomy declares no testDomainPath.".to_owned()))?;
    let package = context.root.join(domain).join("📦️packages/🟦️typescript/🟦️.ts");
    let missing = || Stop::Failed("[schema check] the test domain package exports no SCHEMA_DIAGNOSTIC_CODES table.".to_owned());
    let package_text = read_lossy(&package).ok_or_else(missing)?;
    let export_line = package_text.lines().find(|line| line.contains("SCHEMA_DIAGNOSTIC_CODES") && line.contains(" from \"")).ok_or_else(missing)?;
    let specifier = export_line.split(" from \"").nth(1).and_then(|rest| rest.split('"').next()).ok_or_else(missing)?;
    let table_path = package.parent().unwrap_or(Path::new(".")).join(specifier);
    let table_text = read_lossy(&table_path).ok_or_else(missing)?;
    let mut codes = Vec::new();
    let mut inside = false;
    for line in table_text.lines() {
        if line.starts_with("export const SCHEMA_DIAGNOSTIC_CODE_TABLE = {") { inside = true; continue; }
        if !inside { continue; }
        if line.starts_with("} as const;") { break; }
        if let Some(code) = line.strip_prefix("  \"").and_then(|rest| rest.split_once("\": {")).map(|(code, _)| code) { codes.push(code.to_owned()); }
    }
    if codes.is_empty() { return Err(missing()); }
    Ok(codes)
}

fn check(context: &Context<'_>, args: &[String], out: &mut dyn Write, log: &Log<'_>) -> Result<i32, Stop> {
    let taxonomy = load(context)?;
    let inventory = inventory(context, log, &taxonomy)?;
    let rel = taxonomy.resolution.catalog_path.as_str();
    let absolute = context.root.join(rel);
    let fixture_boundary = args.iter().any(|argument| argument == "--fixture-boundary");
    let mut findings: Vec<Diagnostic> = inventory.diagnostics.iter().chain(&inventory.placement).filter(|finding| !fixture_boundary || finding.code == "schema-fixture-defines-schema").cloned().collect();
    if !fixture_boundary {
        let rendered = render_catalog(&inventory.catalog);
        let (text, parsed) = read_catalog(context, &absolute)?;
        if !absolute.exists() { findings.push(Diagnostic::new("schema-catalog-missing", rel, "Run repo schema generate.")); }
        else if parsed.is_none() { findings.push(Diagnostic::new("schema-catalog-malformed", rel, "The catalog is not a JSON object after a re-read; a concurrent schema generate is still writing it.")); }
        else if text != rendered { findings.push(Diagnostic::new("schema-catalog-stale", rel, "The catalog does not match the schema modules on disk.")); }
    }
    byte_sorted(&mut findings);
    if let Some(index) = args.iter().position(|argument| argument == "--report") {
        let target = args.get(index + 1).filter(|value| !value.is_empty()).ok_or_else(|| Stop::Failed("[schema check] --report requires a path.".to_owned()))?;
        let path = if Path::new(target).is_absolute() { PathBuf::from(target) } else { context.root.join(target) };
        if let Some(parent) = path.parent() { std::fs::create_dir_all(parent).map_err(|error| error.to_string())?; }
        write_atomic(&path, &render_check_report(&findings))?;
        let count = findings.len();
        let _ = writeln!(out, "[schema check] {}", context.say(format!("wrote {count} findings to {target}"), format!("{count} Befunde nach {target} geschrieben")));
    } else {
        for finding in &findings { let _ = writeln!(out, "{}", finding.to_json_line()); }
    }
    let refs: Vec<&Diagnostic> = findings.iter().collect();
    let counts = sorted_counts(&refs);
    let _ = writeln!(out, "[schema check] modules={} scopes={} findings={}", inventory.modules.len(), inventory.catalog.scopes.len(), findings.len());
    for (code, count) in &counts { let _ = writeln!(out, "[schema check] {code}={count}"); }
    let shared = shared_diagnostic_codes(context, &taxonomy)?;
    let unshared: Vec<&String> = counts.keys().filter(|code| !shared.contains(code)).collect();
    let listed = if unshared.is_empty() { String::new() } else { format!(": {}", unshared.iter().map(|code| code.as_str()).collect::<Vec<_>>().join(", ")) };
    let _ = writeln!(out, "[schema check] shared-code-table={} unshared-codes={}{listed}", shared.len(), unshared.len());
    Ok(i32::from(!findings.is_empty()))
}

fn docs(context: &Context<'_>, out: &mut dyn Write, log: &Log<'_>) -> Result<i32, Stop> {
    let taxonomy = load(context)?;
    let inventory = inventory(context, log, &taxonomy)?;
    let rel = taxonomy.resolution.catalog_document_path.as_str();
    write_atomic(&context.root.join(rel), &render_catalog_document(&inventory.catalog))?;
    let scopes = inventory.catalog.scopes.len();
    let _ = writeln!(out, "[schema docs] {rel}: {}", context.say(format!("{scopes} scopes."), format!("{scopes} Scopes.")));
    Ok(0)
}

fn audit(context: &Context<'_>, args: &[String], out: &mut dyn Write, log: &Log<'_>) -> Result<i32, Stop> {
    let index = args.iter().position(|argument| argument == "--out");
    let target = index.and_then(|at| args.get(at + 1)).filter(|value| !value.is_empty()).ok_or_else(|| Stop::Failed("[schema audit] --out <directory> is required.".to_owned()))?;
    let directory = if Path::new(target).is_absolute() { PathBuf::from(target) } else { context.root.join(target) };
    std::fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
    let taxonomy = load(context)?;
    let inventory = inventory(context, log, &taxonomy)?;
    let findings: Vec<&Diagnostic> = inventory.diagnostics.iter().chain(&inventory.placement).collect();
    let counts = sorted_counts(&findings);
    let mut by_level: BTreeMap<String, usize> = BTreeMap::new();
    for module in &inventory.modules { *by_level.entry(module.level.clone().unwrap_or_else(|| "(ineligible)".to_owned())).or_insert(0) += 1; }
    let modules = Json::Array(inventory.modules.iter().map(|module| Json::object([
        ("modulePath", Json::text(module.module_path.clone())),
        ("ownerPath", Json::text(module.owner_path.clone())),
        ("level", module.level.clone().map_or(Json::Null, Json::text)),
        ("facetKindId", Json::text(module.facet_kind_id.clone())),
        ("scopeId", module.scope_id.clone().map_or(Json::Null, Json::text)),
    ])).collect());
    let rows = Json::Array(findings.iter().map(|finding| Json::object([("code", Json::text(finding.code.clone())), ("path", Json::text(finding.path.clone())), ("detail", Json::text(finding.detail.clone()))])).collect());
    let evidence = Json::object([("catalog", crate::render::catalog_json(&inventory.catalog)), ("modules", modules), ("findings", rows)]);
    write_atomic(&directory.join("📊️schema-audit.json"), &format!("{}\n", json::pretty(&evidence)))?;
    let mut lines = vec![
        "# 🧬️ Schema scope audit".to_owned(),
        String::new(),
        format!("- modules: `{}`", inventory.modules.len()),
        format!("- catalogued scopes: `{}`", inventory.catalog.scopes.len()),
        format!("- findings: `{}`", findings.len()),
        String::new(),
        "## Modules per declared level".to_owned(),
        String::new(),
        "| Level | Modules |".to_owned(),
        "| --- | --- |".to_owned(),
    ];
    lines.extend(by_level.iter().map(|(level, count)| format!("| {level} | {count} |")));
    lines.extend([String::new(), "## Findings per code".to_owned(), String::new(), "| Code | Findings |".to_owned(), "| --- | --- |".to_owned()]);
    lines.extend(counts.iter().map(|(code, count)| format!("| `{code}` | {count} |")));
    lines.push(String::new());
    write_atomic(&directory.join("📓️schema-audit.md"), &lines.join("\n"))?;
    let (modules, total) = (inventory.modules.len(), findings.len());
    let _ = writeln!(out, "[schema audit] {}", context.say(format!("{modules} modules, {total} findings -> {target}"), format!("{modules} Module, {total} Befunde -> {target}")));
    Ok(0)
}

fn production_entries(context: &Context<'_>, args: &[String], services: &Services<'_>, out: &mut dyn Write, log: &Log<'_>) -> Result<Dump, Stop> {
    let index = args.iter().position(|argument| argument == "--out");
    let name = index.and_then(|at| args.get(at + 1)).filter(|value| !value.is_empty());
    if index.is_some() && name.is_none() { return Err(Stop::Failed("[schema] --out requires a report name".to_owned())); }
    if let Some(name) = name { report_name(name)?; }
    let schema_text = read_lossy(&context.root.join(MODULE_SCHEMA_DIR).join("🔣️.json")).ok_or_else(|| Stop::Failed(format!("[schema] cannot read {MODULE_SCHEMA_DIR}/🔣️.json")))?;
    let module_schema = json::parse(&schema_text).map_err(|error| Stop::Failed(format!("[schema] {error}")))?;
    log.line(&context.say(format!("producing the registry entries ({SCHEMA_RUST_CRATE})"), format!("Registry-Einträge werden erzeugt ({SCHEMA_RUST_CRATE})")));
    let text = match services.producer.produce(context.root, &|| context.stopped()) {
        Ok(text) if !context.stopped() => text,
        Ok(_) => return Err(Stop::Cancelled),
        Err(_) if context.stopped() => return Err(Stop::Cancelled),
        Err(message) => return Err(Stop::Failed(message)),
    };
    let dump = load_production_entries(&text, &module_schema)?;
    if let Some(name) = name {
        let value = json::parse(&text).map_err(Stop::Failed)?;
        let path = services.reports.publish(context.root, name, &format!("{}\n", json::pretty(&value)))?;
        let _ = writeln!(out, "{path}");
    }
    Ok(dump)
}

fn report_name(name: &str) -> Result<(), Stop> {
    let admitted = name.len() <= 69 && name.ends_with(".json") && name.len() > 5 && name.len() - 5 <= 64 && name.chars().next().is_some_and(|first| first.is_ascii_alphanumeric()) && name[..name.len() - 5].bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'));
    if admitted { Ok(()) } else { Err(Stop::Failed("Declared build report name required".to_owned())) }
}

fn verify(context: &Context<'_>, args: &[String], command: &str, services: &Services<'_>, out: &mut dyn Write, log: &Log<'_>) -> Result<i32, Stop> {
    if args.iter().any(|argument| argument == "--rust-entries") { return Err(Stop::Failed(format!("[schema {command}] Registry inputs are produced fresh; --out names the produced output."))); }
    let taxonomy = load(context)?;
    let dump = production_entries(context, args, services, out, log)?;
    verify_dump(context, args, &taxonomy, &dump, out, log)
}

/// 💉️ Verifies the catalog against an already produced registry dump; the seam the injected dump of the TypeScript `verify` also uses.
fn verify_dump(context: &Context<'_>, args: &[String], taxonomy: &Taxonomy, dump: &Dump, out: &mut dyn Write, log: &Log<'_>) -> Result<i32, Stop> {
    let inventory = inventory(context, log, taxonomy)?;
    let (catalog_rel, document_rel) = (taxonomy.resolution.catalog_path.as_str(), taxonomy.resolution.catalog_document_path.as_str());
    let mut stale: Vec<String> = Vec::new();
    for (rel, rendered) in [(catalog_rel, render_catalog(&inventory.catalog)), (document_rel, render_catalog_document(&inventory.catalog))] {
        if read_lossy(&context.root.join(rel)).is_none_or(|current| current != rendered) { stale.push(rel.to_owned()); }
    }
    let (_, tracked) = read_catalog(context, &context.root.join(catalog_rel))?;
    if let Some(tracked) = tracked {
        let generator = tracked.field("generator").and_then(Json::as_str);
        let version = tracked.field("taxonomySchemaVersion").and_then(Json::as_number);
        if generator != Some(inventory.catalog.generator.as_str()) || version != Some(inventory.catalog.taxonomy_schema_version as f64) { stale.push(format!("{catalog_rel} (provenance)")); }
    }
    let scopes = inventory.catalog.scopes.len();
    if stale.is_empty() {
        let generator = &inventory.catalog.generator;
        let _ = writeln!(out, "[schema verify] {}", context.say(format!("catalog and index are current ({scopes} scopes, generator {generator})."), format!("Katalog und Index sind aktuell ({scopes} Scopes, Generator {generator}).")));
    } else {
        let list = stale.join(", ");
        log.raw(&format!("[schema verify] {}", context.say(format!("stale generated output: {list}. Run repo schema generate && repo schema docs."), format!("veraltete erzeugte Ausgabe: {list}. repo schema generate && repo schema docs ausführen."))));
    }
    let findings = rust_entry_diagnostics(&inventory.catalog, dump, taxonomy, args.iter().any(|argument| argument == "--rust-entries-complete"));
    let registered: std::collections::HashSet<&str> = dump.entries.iter().map(|entry| entry.scope.as_str()).collect();
    for finding in &findings { let _ = writeln!(out, "{}", finding.to_json_line()); }
    let refs: Vec<&Diagnostic> = findings.iter().collect();
    let _ = writeln!(out, "[schema verify] rust entries={} scopes={} of {scopes} catalogued, findings={}", dump.entries.len(), registered.len(), findings.len());
    for (code, count) in &sorted_counts(&refs) { let _ = writeln!(out, "[schema verify] {code}={count}"); }
    Ok(i32::from(!findings.is_empty() || !stale.is_empty()))
}

/// 🏭️ Runs `cargo run` of the schema export binary through the `repo cargo` ingress of this executable and reads the produced dump.
pub struct CargoRelayProducer {
    pub executable: PathBuf,
}

impl Producer for CargoRelayProducer {
    fn produce(&self, root: &Path, stopped: &dyn Fn() -> bool) -> Result<String, String> {
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_nanos());
        let directory = std::env::temp_dir().join(format!("semio-schema-entries-{}-{nonce:x}", std::process::id()));
        std::fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
        let output = directory.join("entries.json");
        let manifest = root.join(MODULE_SCHEMA_DIR).join("📦️packages/🦀️rust/Cargo.toml");
        let result = (|| {
            let mut child = std::process::Command::new(&self.executable)
                .arg("--repo").arg(root).args(["cargo", "--store=shared", "--configuration=prototype", "--", "run", "--locked", "--manifest-path"]).arg(&manifest)
                .args(["-p", SCHEMA_RUST_CRATE, "--bin", "schema-export-entries", "--", "--out"]).arg(&output)
                .current_dir(root).stdin(std::process::Stdio::null()).spawn().map_err(|error| error.to_string())?;
            loop {
                if let Some(status) = child.try_wait().map_err(|error| error.to_string())? {
                    if !status.success() { return Err(format!("the schema registry producer failed ({status})")); }
                    return std::fs::read_to_string(&output).map_err(|error| error.to_string());
                }
                if stopped() { let _ = child.kill(); let _ = child.wait(); return Err("cancelled".to_owned()); }
                std::thread::sleep(std::time::Duration::from_millis(25));
            }
        })();
        let _ = std::fs::remove_dir_all(&directory);
        result
    }
}

/// 📁️ Publishes a report into the repository's report directory with one atomic write.
pub struct DirectoryReports;

impl ReportSink for DirectoryReports {
    fn publish(&self, root: &Path, name: &str, bytes: &str) -> Result<String, String> {
        let directory = root.join(".cache/b/r/reports");
        std::fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
        let path = directory.join(name);
        write_atomic(&path, bytes)?;
        Ok(path.to_string_lossy().into_owned())
    }
}

/// 💉️ Runs `verify` against a ready registry dump instead of producing one; the test seam for dumps the production schema would refuse.
pub fn verify_with_dump(context: &Context<'_>, args: &[String], dump: &Dump, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let log = Log::new(err);
    let result = if args.iter().any(|argument| argument == "--rust-entries") {
        Err(Stop::Failed("[schema verify] Registry inputs are produced fresh; --out names the produced output.".to_owned()))
    } else {
        load(context).and_then(|taxonomy| verify_dump(context, args, &taxonomy, dump, out, &log))
    };
    match result {
        Ok(code) => code,
        Err(Stop::Cancelled) => { log.raw(&format!("[schema verify] {}", context.say("Cancelled.", "Abgebrochen."))); semio_framework_repo_command_context::CANCELLED }
        Err(Stop::Failed(message)) => { log.raw(&message); 1 }
    }
}

/// ▶️ Runs one subcommand with explicit services; `args[0]` names the subcommand.
pub fn run_with(context: &Context<'_>, args: &[String], services: &Services<'_>, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let sub = args.first().map_or("", String::as_str);
    let rest = args.get(1..).unwrap_or_default();
    let log = Log::new(err);
    let result = match sub {
        "generate" => generate(context, rest, out, &log),
        "check" => check(context, rest, out, &log),
        "docs" => docs(context, out, &log),
        "audit" => audit(context, rest, out, &log),
        "verify" | "entries" => verify(context, rest, sub, services, out, &log),
        other => Err(Stop::Failed(context.say(format!("not a catalog subcommand: {other}"), format!("kein Katalog-Unterbefehl: {other}")))),
    };
    match result {
        Ok(code) => code,
        Err(Stop::Cancelled) => { log.raw(&format!("[schema {sub}] {}", context.say("Cancelled.", "Abgebrochen."))); semio_framework_repo_command_context::CANCELLED }
        Err(Stop::Failed(message)) => { log.raw(&message); 1 }
    }
}

/// ▶️ Runs the subcommand named by the first argument and returns the exit code.
pub fn run(context: &Context<'_>, args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let producer = CargoRelayProducer { executable: std::env::current_exe().unwrap_or_else(|_| PathBuf::from("repo")) };
    run_with(context, args, &Services { producer: &producer, reports: &DirectoryReports }, out, err)
}
