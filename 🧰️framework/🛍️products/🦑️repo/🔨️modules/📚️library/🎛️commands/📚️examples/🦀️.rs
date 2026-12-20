//! 📖️ Native `examples <list|verify> [plugin]`: lists the plugin example units and verifies their layout, wiring and payload against
//! the example laws. Walks report progress on stderr and stop on Ctrl-C.
//! @see 🧪️tests/🦀️.rs

use semio_framework_repo_command_context::Context;
use semio_framework_repo_discovery::collation::byte_cmp;
use semio_framework_repo_discovery::crate_entries::{discover_crate_dirs, CrateRef};
use semio_framework_repo_discovery::owner_markers::strip_emoji;
use semio_framework_repo_discovery::source_access::list_dir;
use semio_framework_repo_discovery::surface::{subset_roots, subset_surface_roots};
use semio_framework_repo_discovery::taxonomy::Taxonomy;
use semio_framework_repo_discovery::Stop;
use std::cell::RefCell;
use std::io::Write;
use std::path::Path;

#[path = "../../🚨️policy/🔖️breach/🦀️.rs"]
mod breach;
pub use breach::Breach;
#[path = "../../⚖️laws/🧩️plugin-consistency/✍️handcrafted-mutation/🦀️.rs"]
pub mod handcrafted_mutation;
#[path = "../../⚖️laws/🧩️plugin-consistency/🗺️taxonomy-shape/📚️examples/🦀️.rs"]
pub mod taxonomy_shape_examples;

const PLUGINS: &str = "✏️s/🔌️plugins";

fn is_directory(path: &Path) -> bool { std::fs::metadata(path).is_ok_and(|meta| meta.is_dir()) }

fn plugin_names(root: &Path, filter: Option<&str>) -> Vec<String> {
    let ascii = filter.map(strip_emoji);
    list_dir(&root.join(PLUGINS)).into_iter().map(|(name, _)| name).filter(|name| is_directory(&root.join(PLUGINS).join(name)))
        .filter(|name| filter.is_none_or(|filter| name == filter || Some(&strip_emoji(name)) == ascii.as_ref() || name.contains(filter))).collect()
}

fn slugs(root: &Path, examples: &str, taxonomy: &Taxonomy, roots: &mut Vec<String>) {
    if !is_directory(&root.join(examples)) { return; }
    let reserved = [taxonomy.text("packagesDirName"), taxonomy.text("exampleTestsDirName")];
    for (name, _) in list_dir(&root.join(examples)) {
        if reserved.contains(&name.as_str()) { continue; }
        let slug = format!("{examples}/{name}");
        if is_directory(&root.join(&slug)) { roots.push(slug); }
    }
}

/// 📚️ The example unit directories of the (filtered) plugins, sorted in UTF-8 byte order.
pub fn collect_example_roots(root: &Path, taxonomy: &Taxonomy, filter: Option<&str>) -> Result<Vec<String>, Stop> {
    let mut roots = Vec::new();
    for plugin in plugin_names(root, filter) {
        let owner = format!("{PLUGINS}/{plugin}");
        let container = format!("{owner}/{}", taxonomy.text("artifactsDirName"));
        if root.join(&container).exists() {
            for (child, _) in list_dir(&root.join(&container)) { slugs(root, &format!("{container}/{child}/📚️examples"), taxonomy, &mut roots); }
        }
        for subset in subset_roots(root, &owner, taxonomy)? {
            slugs(root, &format!("{subset}/📚️examples"), taxonomy, &mut roots);
            for surface in subset_surface_roots(root, &subset, taxonomy)? {
                slugs(root, &format!("{surface}/📚️examples"), taxonomy, &mut roots);
            }
        }
    }
    roots.sort_by(|a, b| byte_cmp(a, b));
    Ok(roots)
}

fn list(context: &Context<'_>, taxonomy: &Taxonomy, filter: Option<&str>, out: &mut dyn Write) -> Result<i32, Stop> {
    let roots = collect_example_roots(context.root, taxonomy, filter)?;
    if roots.is_empty() {
        let _ = writeln!(out, "{}", context.say("[examples.list] (none)", "[examples.list] (keine)"));
        return Ok(0);
    }
    let rust_leaf = taxonomy.mapped_filename("exampleFileKinds", "🦀️rust")?;
    let yes = |present: bool| if present { "yes" } else { "no" };
    for root in &roots {
        if context.stopped() { return Err(Stop::Cancelled); }
        let at = |name: &str| context.root.join(root).join(name).exists();
        let _ = writeln!(out, "{root}  leaf={} assets={} tests={} slug={}", yes(at(&rust_leaf)), yes(at(taxonomy.text("exampleAssetsDirName"))), yes(at(taxonomy.text("exampleTestsDirName"))), root.rsplit('/').next().unwrap_or(root));
    }
    let count = roots.len();
    let _ = writeln!(out, "{}", context.say(format!("[examples.list] {count} example unit(s)"), format!("[examples.list] {count} Beispieleinheit(en)")));
    Ok(0)
}

fn filter_crates(crates: Vec<CrateRef>, filter: Option<&str>) -> Vec<CrateRef> {
    let Some(filter) = filter else { return crates };
    let ascii = strip_emoji(filter);
    crates.into_iter().filter(|crate_ref| {
        let id = if crate_ref.plugin_id.is_empty() { strip_emoji(crate_ref.owner_rel.rsplit('/').next().unwrap_or_default()) } else { crate_ref.plugin_id.clone() };
        id == filter || id == ascii || crate_ref.owner_rel.ends_with(&format!("/{filter}")) || strip_emoji(&crate_ref.owner_rel).contains(&ascii)
    }).collect()
}

/// 🔭️ Verifies the example laws for the (filtered) plugins and returns the breaches in law order.
pub fn verify_breaches(context: &Context<'_>, taxonomy: &Taxonomy, filter: Option<&str>, progress: &dyn Fn(usize)) -> Result<Vec<Breach>, Stop> {
    let all = discover_crate_dirs(context.root, taxonomy, context.cancelled, progress)?;
    let crates = filter_crates(all, filter);
    let owners: Vec<&str> = crates.iter().map(|crate_ref| crate_ref.owner_rel.as_str()).collect();
    let ascii = filter.map(strip_emoji);
    let in_scope = |scope: &str| match filter {
        None => true,
        Some(filter) => scope.contains(filter) || strip_emoji(scope).contains(ascii.as_deref().unwrap_or_default()) || owners.iter().any(|owner| scope == *owner || scope.starts_with(&format!("{owner}/"))),
    };
    let mut breaches = taxonomy_shape_examples::crate_entry_breaches(&crates);
    breaches.extend(taxonomy_shape_examples::semio_artifact_examples_breaches(context.root, taxonomy, &crates, context.cancelled)?.into_iter().filter(|breach| in_scope(&breach.scope)));
    breaches.extend(handcrafted_mutation::dead_example_leaf_breaches(context.root, taxonomy, &crates, context.cancelled, progress)?.into_iter().filter(|breach| in_scope(&breach.scope)));
    breaches.extend(handcrafted_mutation::empty_example_breaches(context.root, taxonomy, context.cancelled, progress)?.into_iter().filter(|breach| in_scope(&breach.scope)));
    Ok(breaches)
}

fn verify(context: &Context<'_>, taxonomy: &Taxonomy, filter: Option<&str>, out: &mut dyn Write, err: &RefCell<&mut dyn Write>) -> Result<i32, Stop> {
    let progress = |visited: usize| { let _ = writeln!(err.borrow_mut(), "{}", context.say(format!("[examples.verify] scanned {visited} directories"), format!("[examples.verify] {visited} Verzeichnisse durchsucht"))); };
    let breaches = verify_breaches(context, taxonomy, filter, &progress)?;
    if breaches.is_empty() {
        let suffix = filter.map_or_else(String::new, |filter| format!(" ({filter})"));
        let _ = writeln!(out, "[examples.verify] {}{suffix}", context.say("ok", "in Ordnung"));
        return Ok(0);
    }
    let mut err = err.borrow_mut();
    for breach in &breaches { let _ = writeln!(err, "[examples.verify] {} {}: {}", breach.priority, breach.kind, breach.summary(context.language)); }
    let count = breaches.len();
    let _ = writeln!(err, "{}", context.say(format!("[examples.verify] {count} breach(es)"), format!("[examples.verify] {count} Verstoß/Verstöße")));
    Ok(1)
}

fn usage(context: &Context<'_>, err: &mut dyn Write) {
    let _ = writeln!(err, "{}", context.say("[examples] usage: repo examples <list|verify> [plugin]", "[examples] Verwendung: repo examples <list|verify> [Plugin]"));
}

/// ▶️ Runs `examples`: `list [plugin]`, `verify [plugin]` or `help`. Returns the process exit code.
pub fn run(context: &Context<'_>, args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let sub = args.first().map(String::as_str);
    if matches!(sub, None | Some("help")) {
        usage(context, err);
        return i32::from(sub.is_none());
    }
    let word = sub.unwrap_or_default();
    if !matches!(word, "list" | "verify") {
        let _ = writeln!(err, "{}", context.say(format!("[examples] unknown subcommand {}", serde_quote(word)), format!("[examples] unbekannter Unterbefehl {}", serde_quote(word))));
        return 1;
    }
    let filter = args.get(1).map(String::as_str);
    let err = RefCell::new(err);
    let outcome = Taxonomy::load(context.root).map_err(Stop::Failed).and_then(|taxonomy| if word == "list" { list(context, &taxonomy, filter, out) } else { verify(context, &taxonomy, filter, out, &err) });
    match outcome {
        Ok(code) => code,
        Err(Stop::Cancelled) => context.cancel(&mut **err.borrow_mut(), "examples"),
        Err(Stop::Failed(message)) => { let _ = writeln!(err.borrow_mut(), "[examples] {message}"); 1 }
    }
}

fn serde_quote(text: &str) -> String { serde_json::to_string(text).unwrap_or_default() }

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
