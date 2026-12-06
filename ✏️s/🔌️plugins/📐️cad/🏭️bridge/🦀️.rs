//! 🏭️ Production mutation bridge for `✏️s/🔌️plugins/📐️cad`.
//!
//! `test inventory` runs this and compares what it prints against each owner manifest and its claimed test
//! catalog. Every row is read out of a production aggregate's `DESCRIPTORS`, which the `dsl::Mutations` derive
//! generates from the mutation leaves themselves; a subset's inventory is the descriptors whose leaf `owner` lies
//! inside that subset's owner, so a verb dispatched in production and absent from the manifest is a breach.
//!
//! @see 🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🏭️inventory/📋️orchestration/🟦️.ts — the caller.

extern crate semio_os_kernel as protocol;

use protocol::{Mutation, MutationLeafDescriptor};

/// 🧬️ One aggregate's descriptors, for the snapshot its `#[mutations(snapshot = …)]` names.
fn descriptors<S, M: Mutation<S>>() -> &'static [MutationLeafDescriptor] {
    M::DESCRIPTORS
}

/// 🧭️ Every mutation aggregate the artifact crates below mount, with its type name.
const AGGREGATES: &[(&str, fn() -> &'static [MutationLeafDescriptor])] = &[
    ("CadMutation", descriptors::<semio_s_artifact_cad_cad_model::snapshot::CadSnapshot, semio_s_artifact_cad_cad_mutations::CadMutation>),
];

/// 🗺️ Manifest coordinate (artifact, standard, subset, state-lane surface or `""` for the document) → the owner
/// directory whose leaves it measures, and, where several subsets share one owner directory, the aggregate type-name
/// prefix that is that subset's dispatch.
const COORDINATES: &[(&str, &str, &str, &str, &str, &str)] = &[
    ("s.cad.cad", "1", "any", "", "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any", ""),
];

/// 🎚️ The subset surface directories whose state lanes (config, presence, transient) are never document dispatch.
const SURFACE_DIRS: &[&str] = &["👁️viewer", "✏️editor"];

/// 🧾️ The runtime inventory this bridge answers for one coordinate, `None` when the bridge does not serve it.
fn inventory(command: &str, artifact: &str, standard: &str, subset: &str, surface: &str) -> Option<semio_framework_pack_json::Value> {
    let (_, _, _, _, owner, prefix) = COORDINATES.iter().find(|(a, s, u, f, _, _)| command == "list-mutations" && *a == artifact && *s == standard && *u == subset && *f == surface)?;
    let owner_prefix = format!("{owner}/");
    let in_state_lane = |leaf: &str| surface.is_empty() && leaf.split('/').any(|segment| SURFACE_DIRS.contains(&segment));
    let mut rows: Vec<semio_framework_pack_json::Value> = Vec::new();
    let mut seen: Vec<&str> = Vec::new();
    for descriptor in AGGREGATES.iter().filter(|(name, _)| name.starts_with(prefix)).flat_map(|(_, aggregate)| aggregate().iter()) {
        if !descriptor.owner.starts_with(&owner_prefix) || in_state_lane(&descriptor.owner[owner_prefix.len()..]) || seen.contains(&descriptor.semantic_kind) {
            continue;
        }
        seen.push(descriptor.semantic_kind);
        rows.push(semio_framework_pack_json::object([
            ("id".to_string(), semio_framework_pack_json::Value::from(descriptor.semantic_kind)),
            ("variant".to_string(), semio_framework_pack_json::Value::from(descriptor.aggregate_variant)),
            ("outcomes".to_string(), semio_framework_pack_json::array(descriptor.outcome_classes.iter().map(|class| semio_framework_pack_json::Value::from(class.as_str())))),
        ]));
    }
    let mut fields = vec![
        ("schema".to_string(), semio_framework_pack_json::Value::from("semio.repository-test.runtime-inventory/v2")),
        ("artifact".to_string(), semio_framework_pack_json::Value::from(artifact)),
        ("standard".to_string(), semio_framework_pack_json::Value::from(standard)),
        ("subset".to_string(), semio_framework_pack_json::Value::from(subset)),
    ];
    if !surface.is_empty() {
        fields.push(("surface".to_string(), semio_framework_pack_json::Value::from(surface)));
    }
    fields.extend([
        ("bridgeVersion".to_string(), semio_framework_pack_json::Value::from(1_i64)),
        ("producedBy".to_string(), semio_framework_pack_json::Value::from("semio-cad-mutation-bridge")),
        ("mutations".to_string(), semio_framework_pack_json::array(rows)),
    ]);
    Some(semio_framework_pack_json::object(fields))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (command, artifact, standard, subset, surface) = match args.as_slice() {
        [command, artifact, standard, subset] => (command, artifact, standard, subset, ""),
        [command, artifact, standard, subset, surface] => (command, artifact, standard, subset, surface.as_str()),
        _ => {
            eprintln!("usage: list-mutations <artifact> <standard> <subset> [<surface>]");
            std::process::exit(2);
        }
    };
    let Some(out) = inventory(command, artifact, standard, subset, surface) else {
        eprintln!("this bridge does not answer {command} {artifact} {standard} {subset} {surface}");
        std::process::exit(2);
    };
    println!("{}", semio_framework_pack_json::to_string(&out));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(value: &semio_framework_pack_json::Value) -> String {
        semio_framework_pack_json::to_string(value)
    }

    #[test]
    fn the_document_inventory_lists_production_mutations_once_each() {
        let out = text(&inventory("list-mutations", "s.cad.cad", "1", "any", "").expect("the bridge serves the cad document"));
        assert!(out.contains("\"schema\":\"semio.repository-test.runtime-inventory/v2\""), "{out}");
        assert!(out.contains("\"producedBy\":\"semio-cad-mutation-bridge\""), "{out}");
        let kinds = out.matches("\"outcomes\"").count();
        assert!(kinds > 0, "no mutation rows in {out}");
        assert_eq!(kinds, out.matches("\"variant\"").count(), "{out}");
    }

    #[test]
    fn the_document_inventory_names_no_surface() {
        let out = text(&inventory("list-mutations", "s.cad.cad", "1", "any", "").expect("document"));
        assert!(!out.contains("\"surface\""), "{out}");
    }

    #[test]
    fn an_unserved_coordinate_or_command_is_refused() {
        assert!(inventory("list-mutations", "s.cad.cad", "1", "other", "").is_none());
        assert!(inventory("list-things", "s.cad.cad", "1", "any", "").is_none());
    }
}
