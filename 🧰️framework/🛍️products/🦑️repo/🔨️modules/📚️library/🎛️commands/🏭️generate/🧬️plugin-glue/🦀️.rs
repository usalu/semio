//! 🧬️ `generate plugin-glue [--dry|--dry-run] [plugin]`: deterministic subset inventory per plugin, dry by default. The inventory
//! names every subset directory a plugin owns so discoverability can be validated; the registration body stays hand-authored.
//! @see ../🟦️.ts

use semio_framework_repo_command_context::Context;
use semio_framework_repo_discovery::taxonomy::Taxonomy;
use std::io::Write;

#[path = "../../../⚖️laws/🧩️plugin-consistency/🪆️subset-conformance/🦀️.rs"]
pub(crate) mod subsets;

const PLUGINS: &str = "✏️s/🔌️plugins";

/// ▶️ Emits the inventory; returns the exit code.
pub fn run(context: &Context<'_>, args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    match Taxonomy::load(context.root) { Ok(taxonomy) => run_with(context, &taxonomy, args, out, err), Err(error) => { let _ = writeln!(err, "{error}"); 1 } }
}

/// ▶️ Emits the inventory for an already loaded taxonomy.
pub fn run_with(context: &Context<'_>, taxonomy: &Taxonomy, args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let dry = args.is_empty() || args.iter().any(|word| word == "--dry" || word == "--dry-run");
    let filter = args.iter().find(|word| !word.starts_with("--"));
    let mut plugins: Vec<String> = match std::fs::read_dir(context.root.join(PLUGINS)) {
        Ok(entries) => entries.flatten().filter(|entry| entry.path().is_dir()).map(|entry| entry.file_name().to_string_lossy().into_owned()).collect(),
        Err(error) => { let _ = writeln!(err, "[generate plugin-glue] {PLUGINS}: {error}"); return 1 }
    };
    plugins.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
    let mut emitted = 0;
    for plugin in plugins {
        if context.stopped() { return context.cancel(err, "generate plugin-glue"); }
        if filter.is_some_and(|wanted| plugin != *wanted && !plugin.contains(wanted.as_str())) { continue; }
        let owned: Vec<String> = subsets::list_top_level_subset_dirs(context.root, taxonomy).into_iter().filter(|subset| subset.split('/').nth(2) == Some(plugin.as_str())).collect();
        let mut lines = vec![format!("// GENERATED-BY: repo generate plugin-glue {plugin}"), format!("// subsets={} (registration body still hand-authored until serializer wave; this command validates discoverability)", owned.len())];
        for subset in &owned { lines.push(format!("// subset: {subset}")); emitted += 1; }
        let package = context.root.join(PLUGINS).join(&plugin).join("📦️packages/🦀️rust");
        if !package.join("🦀️.rs").exists() {
            let _ = writeln!(err, "{}", context.say(format!("[generate plugin-glue] skip {plugin}: missing glue.rs"), format!("[generate plugin-glue] {plugin} übersprungen: glue.rs fehlt")));
            continue;
        }
        if dry {
            let _ = writeln!(out, "{}", context.say(format!("[generate plugin-glue] dry {plugin}: {} subsets", owned.len()), format!("[generate plugin-glue] Probelauf {plugin}: {} Teilmengen", owned.len())));
        } else {
            let inventory = package.join("🤖️generated-subset-inventory.txt");
            if let Err(error) = std::fs::write(&inventory, lines.join("\n") + "\n") { let _ = writeln!(err, "[generate plugin-glue] {}: {error}", inventory.display()); return 1; }
            let _ = writeln!(out, "{}", context.say(format!("[generate plugin-glue] wrote {}", inventory.display()), format!("[generate plugin-glue] geschrieben: {}", inventory.display())));
        }
    }
    let _ = writeln!(out, "{}", if dry { context.say(format!("[generate plugin-glue] dry-run inventory for {emitted} subset refs"), format!("[generate plugin-glue] Probelauf-Inventar für {emitted} Teilmengenverweise")) } else { context.say(format!("[generate plugin-glue] wrote inventory for {emitted} subset refs"), format!("[generate plugin-glue] Inventar für {emitted} Teilmengenverweise geschrieben")) });
    0
}
