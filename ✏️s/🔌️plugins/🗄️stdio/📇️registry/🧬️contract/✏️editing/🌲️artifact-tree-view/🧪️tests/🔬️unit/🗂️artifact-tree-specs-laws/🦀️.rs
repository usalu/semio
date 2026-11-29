/// 🗂️ Artifact tree spec laws: per-artifact rows from a language-agnostic fixture, checked against serde_json counts.

fn spec_rows(adapter: &dyn ArtifactTreeAdapter, path: &[usize]) -> Vec<(String, Option<String>)> {
    (0..adapter.child_count(path))
        .map(|index| {
            let mut at = path.to_vec();
            at.push(index);
            let row = adapter.row(&at, Locale::En).unwrap_or_else(|| panic!("row {at:?}"));
            (row.label, row.description)
        })
        .collect()
}

fn json_len_at(value: &serde_json::Value, path: &[&str]) -> usize {
    let mut at = value;
    for step in path {
        at = &at[*step];
    }
    at.as_array().map_or(0, Vec::len)
}

#[test]
fn artifact_specs_name_their_groups_and_items_and_match_the_serde_json_oracle() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🗂️artifact-tree-specs/🔣️.json")).expect("spec fixture");
    for case in fixture["cases"].as_array().expect("cases") {
        let id = case["id"].as_str().expect("id");
        let controller = case["controller"].as_str().expect("controller");
        let spec = artifact_tree_spec_for(controller).unwrap_or_else(|| panic!("{id}: no spec for {controller}"));
        let value = semio_framework_pack_json::from_json_str::<DslValue>(&case["value"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture value");
        let provider = DslSnapshotDetailsProvider::<NativeLazySnapshot>::from_value(value);
        let tree = SpecArtifactTree::new(&provider, spec);
        for (key, rows) in case["expect"].as_object().expect("expect") {
            let path: Vec<usize> = key.split('.').filter(|part| !part.is_empty()).map(|part| part.parse().expect("index")).collect();
            assert_eq!(spec_rows(&tree, &path), expected_rows(rows), "{id}: children of [{key}]");
        }
        for (group, oracle) in case["oracleCounts"].as_object().into_iter().flatten() {
            let path: Vec<&str> = oracle["path"].as_array().expect("path").iter().map(|step| step.as_str().expect("step")).collect();
            let chunk = oracle["chunk"].as_u64().expect("chunk") as usize;
            let total = json_len_at(&case["value"], &path);
            let items = if chunk > 0 { total.div_ceil(chunk) } else { total };
            assert_eq!(tree.child_count(&[group.parse().expect("group")]), items, "{id}: group item count against serde_json at {path:?}");
        }
        if let Some(expected) = case["oracleArenaBodyChildren"].as_u64() {
            let nodes = case["value"]["xmlParts"][0]["document"]["nodes"].as_array().expect("arena nodes");
            let body = nodes.iter().position(|node| node["value"]["name"] == "w:body").expect("body node");
            let mut next = nodes[body]["value"]["first_child"].as_u64();
            let mut siblings = 0;
            while let Some(index) = next {
                siblings += 1;
                next = nodes[index as usize]["nextSibling"].as_u64();
            }
            assert_eq!(siblings, expected, "{id}: arena oracle");
            assert_eq!(tree.child_count(&[0]), siblings as usize, "{id}: spec against the arena oracle");
        }
    }
}

#[test]
fn artifact_specs_are_found_by_controller_kind_and_unknown_kinds_fall_back_to_the_generic_tree() {
    assert!(artifact_tree_spec_for("s.stdio.docx@ecma-376/*#editor").is_some());
    assert!(artifact_tree_spec_for("s.stdio.ifc@4/*#editor").is_none());
    assert!(artifact_tree_spec_for("s.stdio.semio@v1/*#editor").is_none());
    assert!(artifact_tree_spec_for("s.stdio.semio@v1/drawing#editor").is_some());
    assert!(artifact_tree_spec_for("test.artifact-tree#editor").is_none());
}

#[test]
fn artifact_spec_labels_follow_the_language() {
    let spec = artifact_tree_spec_for("s.stdio.zip@2.0/base#editor").expect("zip spec");
    let provider = DslSnapshotDetailsProvider::<NativeLazySnapshot>::from_value(semio_framework_pack_json::from_json_str::<DslValue>(r#"{"entries":[{"name":"a"}]}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());
    let tree = SpecArtifactTree::new(&provider, spec);
    assert_eq!(tree.row(&[0], Locale::De).expect("de").label, "Einträge");
    assert_eq!(tree.row(&[0, 0], Locale::De).expect("de").label, "Eintrag 1 · a");
    assert_eq!(tree.title(Locale::De), "Archiv");
}

const OPAQUE_BY_SCHEMA: &[(&str, &[&str])] = &[("dwg", &["drawing"])];

fn artifacts_root() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../../../🗿️artifacts")
}

fn schema_files(directory: &std::path::Path, found: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = std::fs::read_dir(directory) else { return };
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if path.is_dir() {
            if !matches!(name.as_str(), "target" | "node_modules" | "🧪️tests" | "🔮️oracles") {
                schema_files(&path, found);
            }
        } else if name == "🔣️.json" && path.to_string_lossy().contains("🧬️schema") {
            found.push(path);
        }
    }
}

struct SchemaRegistry {
    documents: Vec<(std::path::PathBuf, serde_json::Value)>,
}

impl SchemaRegistry {
    fn load() -> Self {
        let mut files = Vec::new();
        schema_files(&artifacts_root(), &mut files);
        Self { documents: files.into_iter().filter_map(|path| Some((path.clone(), serde_json::from_str(&std::fs::read_to_string(&path).ok()?).ok()?))).collect() }
    }

    fn by_id(&self, id: &str) -> Option<&serde_json::Value> {
        self.documents.iter().map(|(_, document)| document).find(|document| document["$id"] == id)
    }

    fn resolve<'a>(&'a self, mut node: &'a serde_json::Value, mut document: &'a serde_json::Value) -> (&'a serde_json::Value, &'a serde_json::Value) {
        for _ in 0..20 {
            let Some(reference) = node["$ref"].as_str() else { break };
            let Some((url, pointer)) = reference.split_once("#/") else { break };
            let target = if url.is_empty() { Some(document) } else { self.by_id(url) };
            let Some(target) = target else { break };
            let Some(next) = pointer.split('/').try_fold(target, |at, step| at.get(step)) else { break };
            (node, document) = (next, target);
        }
        (node, document)
    }

    fn properties<'a>(&'a self, node: &'a serde_json::Value, document: &'a serde_json::Value, depth: usize) -> Vec<(&'a str, &'a serde_json::Value, &'a serde_json::Value)> {
        let (node, document) = self.resolve(node, document);
        let mut found: Vec<(&str, &serde_json::Value, &serde_json::Value)> = Vec::new();
        if depth > 8 {
            return found;
        }
        if let Some(properties) = node["properties"].as_object() {
            found.extend(properties.iter().map(|(key, value)| (key.as_str(), value, document)));
        }
        for combinator in ["allOf", "anyOf", "oneOf"] {
            for part in node[combinator].as_array().into_iter().flatten() {
                for entry in self.properties(part, document, depth + 1) {
                    if !found.iter().any(|(key, _, _)| *key == entry.0) {
                        found.push(entry);
                    }
                }
            }
        }
        found
    }

    fn step<'a>(&'a self, node: &'a serde_json::Value, document: &'a serde_json::Value, key: &str) -> Option<(&'a serde_json::Value, &'a serde_json::Value)> {
        self.properties(node, document, 0).into_iter().find(|(name, _, _)| *name == key).map(|(_, value, owner)| (value, owner))
    }

    fn items<'a>(&'a self, node: &'a serde_json::Value, document: &'a serde_json::Value) -> Option<(&'a serde_json::Value, &'a serde_json::Value)> {
        let (node, document) = self.resolve(node, document);
        node.get("items").map(|items| self.resolve(items, document))
    }

    fn holds(&self, kind: &str, root: &serde_json::Value, path: &[&str], label_fields: &[&str]) -> bool {
        let mut at = (root, root);
        let mut walked: Vec<&str> = Vec::new();
        for key in path {
            let Some(next) = self.step(at.0, at.1, key) else {
                let (resolved, _) = self.resolve(at.0, at.1);
                let opaque = resolved["type"] == "object" && self.properties(resolved, at.1, 0).is_empty() && OPAQUE_BY_SCHEMA.iter().any(|(owner, prefix)| *owner == kind && walked.starts_with(prefix));
                return opaque;
            };
            at = next;
            walked.push(key);
        }
        if label_fields.iter().all(|field| *field == "@variant") {
            return true;
        }
        let Some(item) = self.items(at.0, at.1) else { return false };
        label_fields.iter().filter(|field| **field != "@variant").all(|field| self.step(item.0, item.1, field).is_some())
    }
}

fn spec_requirements(spec: &ArtifactTreeSpec) -> Vec<(Vec<&'static str>, Vec<&'static str>)> {
    let mut required = Vec::new();
    for group in spec.groups {
        match group.source {
            TreeSource::Fields { path, .. } => required.push((path.to_vec(), group.label_fields.to_vec())),
            TreeSource::Tagged { root } => required.push((root.to_vec(), Vec::new())),
            TreeSource::XmlRoot { root, .. } => required.push((root.to_vec(), Vec::new())),
            TreeSource::XmlPart { .. } | TreeSource::XmlPartItems { .. } => required.push((vec!["xmlParts"], vec!["path", "document"])),
        }
    }
    required
}

#[test]
fn every_spec_path_exists_in_the_artifact_snapshot_schema() {
    let registry = SchemaRegistry::load();
    assert!(registry.documents.len() > 20, "the schema registry holds {} documents", registry.documents.len());
    let mut report = Vec::new();
    for spec in artifact_tree_specs() {
        let (artifact, subset) = spec.kind.split_once('/').map_or((spec.kind, None), |(artifact, subset)| (artifact, Some(subset)));
        let snapshots: Vec<&serde_json::Value> = registry
            .documents
            .iter()
            .filter(|(path, _)| {
                let text = path.to_string_lossy();
                text.ends_with("📸️snapshot/🔣️.json")
                    && path.strip_prefix(artifacts_root()).ok().and_then(|relative| relative.components().next()).is_some_and(|first| first.as_os_str().to_string_lossy().ends_with(artifact))
                    && subset.is_none_or(|subset| path.components().any(|part| part.as_os_str().to_string_lossy().ends_with(subset) && text.contains(&format!("/subsets/{}", part.as_os_str().to_string_lossy()))))
            })
            .map(|(_, document)| document)
            .collect();
        if snapshots.is_empty() {
            report.push(format!("{}: no snapshot schema found", spec.kind));
            continue;
        }
        for (path, label_fields) in spec_requirements(spec) {
            if !snapshots.iter().any(|root| registry.holds(artifact, root, &path, &label_fields)) {
                report.push(format!("{}: {path:?} with labels {label_fields:?} is in no snapshot schema", spec.kind));
            }
        }
    }
    assert!(report.is_empty(), "spec paths missing from the artifact schemas:\n{}", report.join("\n"));
}

#[test]
fn every_spec_has_a_fixture_case_and_the_opaque_exceptions_are_still_opaque() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🗂️artifact-tree-specs/🔣️.json")).expect("spec fixture");
    let covered: std::collections::BTreeSet<&str> = fixture["cases"].as_array().expect("cases").iter().filter_map(|case| artifact_tree_spec_for(case["controller"].as_str()?)).map(|spec| spec.kind).collect();
    let missing: Vec<&str> = artifact_tree_specs().iter().map(|spec| spec.kind).filter(|kind| !covered.contains(kind)).collect();
    assert!(missing.is_empty(), "spec kinds without a fixture case: {missing:?}");
    let registry = SchemaRegistry::load();
    for (artifact, prefix) in OPAQUE_BY_SCHEMA {
        let still_opaque = registry.documents.iter().filter(|(path, _)| path.to_string_lossy().ends_with("📸️snapshot/🔣️.json") && path.to_string_lossy().contains(artifact)).all(|(_, root)| {
            let Some(node) = prefix.iter().try_fold((root, root), |at, key| registry.step(at.0, at.1, key)) else { return true };
            registry.properties(node.0, node.1, 0).is_empty()
        });
        assert!(still_opaque, "{artifact}: {prefix:?} now has a typed schema; drop its OPAQUE_BY_SCHEMA entry");
    }
}
