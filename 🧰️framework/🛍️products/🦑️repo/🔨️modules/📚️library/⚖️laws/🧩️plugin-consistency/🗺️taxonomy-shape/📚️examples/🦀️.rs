//! 📚️ Example layout law: at least one emoji-slug unit under each artifact and each surface `📚️examples/`, each with its definition
//! leaves, `🖼️assets/` and `🧪️tests/`; no plural facet directories and no `📚️examples` at a plugin container.
//! @see ../../../../🚨️policy/🔖️breach/🦀️.rs

use semio_framework_repo_discovery::crate_entries::{new_surface_priority, CrateRef};
use semio_framework_repo_discovery::owner_markers::strip_emoji;
use semio_framework_repo_discovery::source_access::readdir_safe;
use semio_framework_repo_discovery::surface::surface_roots;
use semio_framework_repo_discovery::taxonomy::Taxonomy;
use semio_framework_repo_discovery::Stop;
use std::collections::HashSet;
use std::path::Path;

use crate::Breach;

const EXAMPLES: &str = "📚️examples";
const KIND: &str = "taxonomy/semio-examples";

/// 🎯️ Matches the schema's `^.+️[a-z0-9]+(?:-[a-z0-9]+)*$` example slug pattern, the only pattern the taxonomy declares.
pub fn slug_ok(slug: &str) -> bool {
    let kebab = |rest: &str| !rest.is_empty() && rest.split('-').all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()));
    slug.char_indices().filter(|(_, c)| *c == '\u{FE0F}').any(|(index, _)| {
        let prefix = &slug[..index];
        !prefix.is_empty() && !prefix.contains(['\n', '\r', '\u{2028}', '\u{2029}']) && kebab(&slug[index + '\u{FE0F}'.len_utf8()..])
    })
}

fn size_of(path: &Path) -> Option<u64> { std::fs::metadata(path).ok().map(|meta| meta.len()) }

struct Law<'a> {
    root: &'a Path,
    taxonomy: &'a Taxonomy,
    leaves: [String; 4],
}

impl Law<'_> {
    fn unit(&self, example: &str, scope: &str, priority: &'static str, out: &mut Vec<Breach>) -> Result<(), Stop> {
        let (root, taxonomy) = (self.root, self.taxonomy);
        let slug = example.rsplit('/').next().unwrap_or_default();
        let b = |id: String, en: String, de: String| Breach::new(id, KIND, scope, priority, en, de);
        if taxonomy.list("forbiddenExampleSlugs").contains(&slug) || !slug_ok(slug) {
            out.push(b(format!("semio-examples-slug-{example}"), format!("\"{example}\" is not a valid emoji+VS16+kebab example slug"), format!("\"{example}\" ist kein gültiger Emoji+VS16+Kebab-Beispiel-Slug")));
        }
        for plural in taxonomy.list("forbiddenExamplePluralDirs") {
            if root.join(example).join(plural).exists() {
                out.push(b(format!("semio-examples-plural-{example}-{plural}"), format!("\"{example}/{plural}\" plural example facet dir is forbidden"), format!("\"{example}/{plural}\" Plural-Beispiel-Facettenverzeichnis ist verboten")));
            }
        }
        let [rust_leaf, ts_leaf, rust_test, ts_test] = &self.leaves;
        for (leaf, tag) in [(rust_leaf, "rs"), (ts_leaf, "ts")] {
            if !root.join(example).join(leaf).exists() {
                out.push(b(format!("semio-examples-leaf-{tag}-{example}"), format!("\"{example}\" is missing definition leaf {leaf}"), format!("\"{example}\" fehlt das Definitionsblatt {leaf}")));
            }
        }
        let (assets, tests) = (taxonomy.text("exampleAssetsDirName"), taxonomy.text("exampleTestsDirName"));
        let assets_rel = format!("{example}/{assets}");
        if !root.join(&assets_rel).exists() {
            out.push(b(format!("semio-examples-assets-{example}"), format!("\"{example}\" is missing {assets}/"), format!("\"{example}\" fehlt {assets}/")));
        } else {
            for (name, is_directory) in readdir_safe(root, &assets_rel)? {
                if !is_directory && size_of(&root.join(&assets_rel).join(&name)) == Some(0) {
                    out.push(b(format!("semio-examples-zero-byte-asset-{example}-{name}"), format!("\"{assets_rel}/{name}\" is a 0-byte placeholder asset"), format!("\"{assets_rel}/{name}\" ist ein Platzhalter-Asset mit 0 Byte")));
                }
            }
        }
        let tests_rel = format!("{example}/{tests}");
        if !root.join(&tests_rel).exists() {
            out.push(b(format!("semio-examples-tests-{example}"), format!("\"{example}\" is missing {tests}/"), format!("\"{example}\" fehlt {tests}/")));
        } else {
            let kinds: Vec<String> = std::iter::once(tests_rel.clone()).chain(readdir_safe(root, &tests_rel)?.into_iter().filter(|(_, is_directory)| *is_directory).map(|(name, _)| format!("{tests_rel}/{name}"))).collect();
            for (leaf, tag) in [(rust_test, "rs"), (ts_test, "ts")] {
                if !kinds.iter().any(|dir| root.join(dir).join(leaf).exists()) {
                    out.push(b(format!("semio-examples-test-{tag}-{example}"), format!("\"{tests_rel}\" is missing {leaf}"), format!("\"{tests_rel}\" fehlt {leaf}")));
                }
            }
        }
        Ok(())
    }

    fn units(&self, examples: &str, scope: &str, priority: &'static str, out: &mut Vec<Breach>, empty_id: String) -> Result<(), Stop> {
        let sets: Vec<String> = readdir_safe(self.root, examples)?.into_iter().filter(|(name, is_directory)| *is_directory && name != self.taxonomy.text("packagesDirName") && name != self.taxonomy.text("exampleTestsDirName")).map(|(name, _)| name).collect();
        if sets.is_empty() {
            out.push(Breach::new(empty_id, KIND, scope, priority, format!("\"{examples}\" has no example slug directory"), format!("\"{examples}\" enthält kein Beispiel-Slug-Verzeichnis")));
        }
        for set in sets { self.unit(&format!("{examples}/{set}"), scope, priority, out)?; }
        Ok(())
    }
}

/// 📏️ Every breach of the example layout for the given crates, in crate and directory order. Only a plugin container (an owner holding
/// `🗿️artifacts/`) is checked for a root `📚️examples`; an artifact is satisfied by its own `📚️examples/` or a subset's, and only its own
/// units (when no subset has examples: beside subset ones it is a manifest or catalog) and surface units are validated. An artifact
/// without a `🧬️schema/` is no document kind and owes no example.
pub fn semio_artifact_examples_breaches(root: &Path, taxonomy: &Taxonomy, crates: &[CrateRef], cancelled: &dyn Fn() -> bool) -> Result<Vec<Breach>, Stop> {
    let leaf = |mapping: &str, key: &str| taxonomy.mapped_filename(mapping, key);
    let leaves = [leaf("exampleFileKinds", "🦀️rust")?, leaf("exampleFileKinds", "🟦️typescript")?, leaf("exampleTestFileKinds", "🦀️rust")?, leaf("exampleTestFileKinds", "🟦️typescript")?];
    let law = Law { root, taxonomy, leaves };
    let mut out = Vec::new();
    let mut validated = HashSet::new();
    let mut owners = HashSet::new();
    let directories = |rel: &str| -> Result<Vec<String>, Stop> { Ok(readdir_safe(root, rel)?.into_iter().filter(|(_, is_directory)| *is_directory).map(|(name, _)| name).collect()) };
    let (standards_dir, subsets_dir) = (taxonomy.text("standardsDirName"), taxonomy.text("subsetsDirName"));
    let has_subset_examples = |artifact_rel: &str| -> Result<bool, Stop> {
        for standard in directories(&format!("{artifact_rel}/{standards_dir}"))? {
            for subset in directories(&format!("{artifact_rel}/{standards_dir}/{standard}/{subsets_dir}"))? {
                if root.join(format!("{artifact_rel}/{standards_dir}/{standard}/{subsets_dir}/{subset}/{EXAMPLES}")).exists() { return Ok(true); }
            }
        }
        Ok(false)
    };
    for crate_ref in crates {
        if cancelled() { return Err(Stop::Cancelled); }
        let owner = &crate_ref.owner_rel;
        if !owners.insert(owner.clone()) { continue; }
        let scope_id = if crate_ref.plugin_id.is_empty() { strip_emoji(owner.rsplit('/').next().unwrap_or_default()) } else { crate_ref.plugin_id.clone() };
        let priority = new_surface_priority(crate_ref, "medium");
        let artifacts_root = format!("{owner}/{}", taxonomy.text("artifactsDirName"));
        if root.join(&artifacts_root).exists() && root.join(owner).join(EXAMPLES).exists() {
            let high = new_surface_priority(crate_ref, "high");
            out.push(Breach::new(format!("semio-examples-plugin-root-{owner}"), KIND, &scope_id, high, format!("\"{owner}/{EXAMPLES}\" must not exist at plugin root"), format!("\"{owner}/{EXAMPLES}\" darf im Plugin-Wurzelverzeichnis nicht existieren")));
        }
        for artifact in directories(&artifacts_root)? {
            let artifact_rel = format!("{artifacts_root}/{artifact}");
            let examples = format!("{artifact_rel}/{EXAMPLES}");
            let scope = format!("{scope_id}/{}", strip_emoji(&artifact));
            let has_own = root.join(&examples).exists();
            let has_subset = has_subset_examples(&artifact_rel)?;
            if !has_own && !has_subset {
                if root.join(&artifact_rel).join("🧬️schema").exists() {
                    out.push(Breach::new(format!("semio-examples-missing-{examples}"), KIND, &scope, priority, format!("\"{examples}\" is missing"), format!("\"{examples}\" fehlt")));
                }
            } else if !has_subset && validated.insert(examples.clone()) {
                law.units(&examples, &scope, priority, &mut out, format!("semio-examples-empty-{examples}"))?;
            }
        }
        for surface in surface_roots(root, owner, taxonomy)? {
            let mut tail = surface.rsplit('/');
            let (role, subset) = (tail.next().unwrap_or_default(), tail.next().unwrap_or_default());
            let scope = format!("{scope_id}/{}/{}", strip_emoji(subset), strip_emoji(role));
            let examples = format!("{surface}/{EXAMPLES}");
            if !root.join(&examples).exists() { continue; }
            if validated.insert(examples.clone()) { law.units(&examples, &scope, priority, &mut out, format!("semio-examples-surface-empty-{examples}"))?; }
        }
    }
    Ok(out)
}

/// 🚪️ A crate whose manifest declares no Rust entry file the repository contains is reported instead of aborting the run.
pub fn crate_entry_breaches(crates: &[CrateRef]) -> Vec<Breach> {
    crates.iter().filter(|crate_ref| crate_ref.lib_rel_path.is_empty()).map(|crate_ref| Breach::new(
        format!("crate-entry-unresolved-{}", crate_ref.dir), "taxonomy/crate-entry", &crate_ref.dir, new_surface_priority(crate_ref, "high"),
        format!("\"{}\" declares no Rust entry file the repository contains", crate_ref.dir),
        format!("\"{}\" deklariert keine Rust-Einstiegsdatei, die das Repository enthält", crate_ref.dir),
    )).collect()
}
