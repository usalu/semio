//! 🗃️ Stable machine-readable and human-readable renderings of the census and of its duplicate evidence, byte-identical to the
//! TypeScript renderers (`JSON.stringify(value, null, 2)` plus a trailing newline).
//! @see ../🟦️.ts

use crate::census::{Census, Cluster, Edge, Problem, Record};
use semio_framework_io_ordered_json::Json;

fn strings(values: &[String]) -> Json { Json::arr(values.iter().map(|value| Json::str(value.as_str()))) }

fn record(row: &Record) -> Json {
    Json::obj().with("id", Json::str(&*row.id)).with("currentPath", Json::str(&*row.current_path)).with("collectionPath", Json::str(&*row.collection_path)).with("kind", Json::str(&*row.kind))
        .with("responsibility", Json::str(&*row.responsibility)).with("ownerAncestry", strings(&row.owner_ancestry)).with("languageMirrors", strings(&row.language_mirrors))
        .with("packages", strings(&row.packages)).with("provenance", Json::str(row.provenance)).with("publicSymbols", strings(&row.public_symbols)).with("schemaContracts", strings(&row.schema_contracts))
        .with("staticImports", strings(&row.static_imports)).with("runtimeMounts", strings(&row.runtime_mounts)).with("registrations", strings(&row.registrations)).with("packageEntrypoints", Json::arr([]))
        .with("reverseDependencies", strings(&row.reverse_dependencies)).with("productionConsumers", strings(&row.production_consumers)).with("excludedConsumers", strings(&row.excluded_consumers))
        .with("currentOwner", Json::str(&*row.current_owner)).with("computedLowestCommonOwner", row.lowest_common_owner.as_deref().map_or(Json::Null, Json::str)).with("proposedDisposition", Json::str(row.disposition))
        .with("duplicateClusters", strings(&row.duplicate_clusters)).with("applicableInstructions", strings(&row.instructions)).with("dirtyConflicts", Json::arr([])).with("generatorInputs", strings(&row.generator_inputs))
        .with("tests", strings(&row.tests)).with("runtimeSurfaces", strings(&row.runtime_surfaces)).with("leaseId", Json::Null)
}

fn edge(row: &Edge) -> Json {
    Json::obj().with("from", Json::str(&*row.from)).with("to", Json::str(&*row.to)).with("source", Json::str(&*row.source)).with("target", Json::str(&*row.target))
        .with("mechanism", Json::str(row.mechanism)).with("production", Json::Bool(row.production))
}

fn problem(row: &Problem) -> Json {
    Json::obj().with("code", Json::str(&*row.code)).with("severity", Json::str("error")).with("path", Json::str(&*row.path)).with_some("componentId", row.component.as_deref().map(Json::str)).with("message", Json::str(&*row.message))
}

fn cluster(row: &Cluster) -> Json {
    Json::obj().with("id", Json::str(&*row.id)).with("hash", Json::str(&*row.hash)).with("componentIds", strings(&row.components)).with("paths", strings(&row.paths))
}

/// 🗃️ The machine-readable census.
pub fn census_json(census: &Census) -> String {
    let nodes = census.records.iter().map(|row| Json::str(&*row.id));
    let value = Json::obj().with("records", Json::arr(census.records.iter().map(record)))
        .with("graph", Json::obj().with("nodes", Json::arr(nodes)).with("edges", Json::arr(census.edges.iter().map(edge))))
        .with("problems", Json::arr(census.problems.iter().map(problem))).with("duplicates", Json::arr(census.duplicates.iter().map(cluster)));
    format!("{}\n", value.pretty())
}

fn cell(value: &str) -> String { value.replace('|', "\\|").replace('\n', " ") }

/// 📓️ The human-readable census companion.
pub fn census_markdown(census: &Census) -> String {
    let mut lines = vec![
        "# Semantic Census".to_owned(), String::new(), format!("- Components: {}", census.records.len()), format!("- Consumer edges: {}", census.edges.len()),
        format!("- Problems: {}", census.problems.len()), format!("- Duplicate evidence clusters: {}", census.duplicates.len()), String::new(),
        "| Semantic ID | Kind | Current path | Owner | Production consumers | Disposition |".to_owned(), "|---|---|---|---|---:|---|".to_owned(),
    ];
    lines.extend(census.records.iter().map(|row| format!("| {} | {} | {} | {} | {} | {} |", cell(&row.id), row.kind, cell(&row.current_path), cell(&row.current_owner), row.production_consumers.len(), row.disposition)));
    lines.push(String::new());
    format!("{}\n", lines.join("\n"))
}

/// 🔣️ The machine-readable duplicate evidence.
pub fn duplicates_json(census: &Census) -> String { format!("{}\n", Json::obj().with("duplicates", Json::arr(census.duplicates.iter().map(cluster))).pretty()) }

/// 🧾️ The human-readable duplicate evidence without semantic conclusions.
pub fn duplicates_markdown(census: &Census) -> String {
    let mut lines = vec!["# Semantic Duplicate Evidence".to_owned(), String::new(), "Similarity is evidence only. It never authorizes extraction, relocation, or deletion.".to_owned(), String::new()];
    for row in &census.duplicates {
        lines.extend([format!("## {}", row.id), String::new(), format!("- SHA-256: `{}`", row.hash), format!("- Components: {}", row.components.join(", ")), String::new()]);
        lines.extend(row.paths.iter().map(|path| format!("- {path}")));
        lines.push(String::new());
    }
    if census.duplicates.is_empty() { lines.extend(["No cross-component exact-syntax clusters found.".to_owned(), String::new()]); }
    format!("{}\n", lines.join("\n"))
}
