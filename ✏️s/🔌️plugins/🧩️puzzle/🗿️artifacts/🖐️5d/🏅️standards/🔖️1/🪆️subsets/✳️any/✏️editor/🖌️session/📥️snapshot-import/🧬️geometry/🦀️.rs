//! 🧬️ Unpublished preparation of a bounded exact Block 5D geometry catalog.

use crate::standards::v1::subsets::any::schema::document_records::{Puzzle5dAttribute, Puzzle5dAuthor, Puzzle5dBlockRule, Puzzle5dBlockSource, Puzzle5dCatalogGripKind, Puzzle5dCatalogPartKind, Puzzle5dGripTemplate, Puzzle5dKindCatalogs, Puzzle5dKindCompatibility, Puzzle5dKindPresentation2d, Puzzle5dKindPresentation3d, Puzzle5dRepresentation};
use crate::standards::v1::subsets::any::schema::mutations::{Puzzle5dMutation, connect_kind_compatibility};
use semio_framework_pack_json::Value;
#[path = "🛬️native/🦀️.rs"]
pub mod native;
#[path = "🛬️owner/🦀️.rs"]
pub mod owner;
#[path = "📨️media/🦀️.rs"]
pub mod media;
#[path = "🔀️projection/🦀️.rs"]
mod projection;
pub use projection::GeometryCatalogProjection;
#[path = "🧩️merge/🦀️.rs"]
mod merge;
pub use merge::GeometryCatalogMerge;
#[path = "../../../../../../../../../../../🧱️block/🔨️modules/🔀️exchange/🖐️5d/🧬️schema/🦀️.rs"]
mod codec;
#[path = "../../../../../../../../../../../🧱️block/🔨️modules/🔀️exchange/🎒️catalog-bundles/🦀️.rs"]
mod bundle;
use std::collections::BTreeMap;

/// 📥️ Shared staged catalog merge for both document media and local file imports.
#[derive(Default, semio_framework_value::RetireOwned)]
pub struct GeometryCatalogImport {
    incoming: Option<Puzzle5dKindCatalogs>,
    base: Option<Puzzle5dKindCatalogs>,
    merge: Option<GeometryCatalogMerge>,
    output: Option<Puzzle5dKindCatalogs>,
    rule_mutations: Vec<Puzzle5dMutation>,
    rope_grip: usize,
    rope_cursor: usize,
    rope_match: Option<usize>,
    fastener_cursor: usize,
    fastener_offset: usize,
    fastener_matches: usize,
    checking_fastener: bool,
}

impl GeometryCatalogImport {
    pub fn set_input(&mut self, incoming: Puzzle5dKindCatalogs) { self.incoming = Some(incoming); }
    pub fn has_input(&self) -> bool { self.incoming.is_some() }
    pub fn has_output(&self) -> bool { self.output.is_some() }
    pub fn take_output(&mut self) -> Option<Puzzle5dKindCatalogs> { self.output.take() }
    pub fn take_rule_mutations(&mut self) -> Vec<Puzzle5dMutation> { std::mem::take(&mut self.rule_mutations) }
    pub fn rule_count(&self) -> usize {
        self.incoming.as_ref().into_iter().flat_map(|catalog| &catalog.parts)
            .filter_map(|part| part.block_source.as_ref()).map(|source| source.compatibility.len()).sum()
    }

    /// 🪢️ Captures the revision-matched catalog and checks each referenced default rope.
    pub fn set_base(&mut self, base: Puzzle5dKindCatalogs, active: &[Puzzle5dKindCompatibility]) -> Result<(), &'static str> {
        self.base = Some(base);
        let incoming = self.incoming.as_ref().ok_or("puzzle5d geometry import lost its decoded catalog")?;
        let base = self.base.as_ref().expect("base installed");
        let kinds = |id: &str| incoming.grips.iter().chain(&base.grips).any(|kind| kind.id == id);
        let rules = incoming.parts.iter().filter_map(|part| part.block_source.as_ref()).flat_map(|source| &source.compatibility);
        for rule in rules {
            if !kinds(&rule.source) || !kinds(&rule.target) { return Err("unresolved-compatibility-kind"); }
            if let Some(current) = active.iter().find(|row| row.source == rule.source && row.target == rule.target) {
                if current.bidirectional != rule.bidirectional || current.important || current.specificity != Default::default() {
                    return Err("conflicting-compatibility-pair");
                }
            } else {
                self.rule_mutations.push(connect_kind_compatibility(rule.source.clone(), rule.target.clone(), rule.bidirectional, false, Default::default(), None));
            }
        }
        if active.len().saturating_add(self.rule_mutations.len()) > super::PUZZLE5D_IMPORT_SEMANTIC_ITEMS {
            return Err("compatibility-budget-exceeded");
        }
        Ok(())
    }

    fn validate_rope_turn(&mut self) -> Result<bool, &'static str> {
        let incoming = self.incoming.as_ref().ok_or("missing geometry catalog")?;
        let base = self.base.as_ref().ok_or("missing geometry authority")?;
        let Some(grip) = incoming.grips.get(self.rope_grip) else { return Ok(true); };
        if grip.default_rope_kind.is_empty() { self.rope_grip += 1; return Ok(false); }
        if grip.default_rope_kind.len() > 2048 || grip.default_rope_kind.chars().count() > 512 { return Err("rope-kind-limit"); }
        if !self.checking_fastener {
            if let Some(rope) = base.ropes.get(self.rope_cursor) {
                if rope.id == grip.default_rope_kind {
                    if self.rope_match.replace(self.rope_cursor).is_some() { return Err("ambiguous-rope-kind"); }
                }
                self.rope_cursor += 1;
                return Ok(false);
            }
            let index = self.rope_match.ok_or("unresolved-rope-kind")?;
            if base.ropes[index].default_fastener_kind.is_empty() {
                self.rope_grip += 1; self.rope_cursor = 0; self.rope_match = None;
            } else { self.checking_fastener = true; }
            return Ok(false);
        }
        let reference = &base.ropes[self.rope_match.expect("matched rope")].default_fastener_kind;
        if let Some(fastener) = base.fasteners.get(self.fastener_cursor) {
            let candidate = &fastener.id;
            let end = self.fastener_offset.saturating_add(1024).min(reference.len());
            let matched = reference.len() == candidate.len() && reference.as_bytes()[self.fastener_offset..end] == candidate.as_bytes()[self.fastener_offset..end];
            if matched && end < reference.len() { self.fastener_offset = end; }
            else {
                if matched { self.fastener_matches += 1; if self.fastener_matches > 1 { return Err("ambiguous-fastener-kind"); } }
                self.fastener_cursor += 1; self.fastener_offset = 0;
            }
            return Ok(false);
        }
        if self.fastener_matches != 1 { return Err("unresolved-fastener-kind"); }
        self.rope_grip += 1; self.rope_cursor = 0; self.rope_match = None; self.fastener_cursor = 0; self.fastener_matches = 0; self.checking_fastener = false;
        Ok(false)
    }

    /// 💾️ Quotes the next allocation before advancing the merge.
    pub fn next_capacity_bytes(&self) -> usize { self.merge.as_ref().map_or(0, GeometryCatalogMerge::next_capacity_bytes) }

    /// ⏭️ Performs one paid comparison or ownership transfer and reports settlement and progress.
    pub fn advance(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<(bool, bool), semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{RetainedCloneStep, RetainedWorkOutcome, ValueError};
        if cx.should_yield() { return Ok((false, false)); }
        if self.merge.is_none() && !self.validate_rope_turn().map_err(|error| semio_framework_job::OriginalTurnFailure::from(ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, error)))? {
            cx.consume_fuel(1);
            return Ok((false, true));
        }
        let grant = cx.retained_grant();
        let mut complete = false;
        let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| -> Result<_, ValueError> {
            let progress = if let Some(merge) = self.merge.as_mut() {
                if merge.ready() {
                    let (finished, progress) = merge.take(&mut self.output, effect)?;
                    complete = finished;
                    progress
                } else {
                    merge.step(effect)?
                }
            } else {
                let (merge, progress) = GeometryCatalogMerge::admit(&mut self.base, &mut self.incoming, effect)?;
                self.merge = merge;
                progress
            };
            Ok(RetainedCloneStep::Progress(progress))
        })? else { return Ok((false, false)); };
        let progress = semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?.progress();
        Ok((complete, progress != Default::default()))
    }
}

/// 📦️ Maximum UTF-8 bytes in the exact catalog wire format.
pub const GEOMETRY_FILE_LIMIT: usize = codec::MAX_BYTES;

/// 📎️ Recognizes the natural filename published by Block's Puzzle Catalog export.
pub fn is_geometry_catalog_file(name: &str) -> bool {
    is_geometry_bundle_file(name) || has_suffix(name, ".puzzle-catalog.json")
}

/// 🎒️ Identifies catalogs downloaded with attached binary representations.
pub fn is_geometry_bundle_file(name: &str) -> bool { has_suffix(name, ".puzzle-catalog.zip") }

fn has_suffix(name: &str, suffix: &str) -> bool {
    name.len() > suffix.len() && name.as_bytes()[name.len() - suffix.len()..].eq_ignore_ascii_case(suffix.as_bytes())
}

fn text(value: &Value) -> Result<&str, &'static str> { value.as_str().ok_or("invalid-text") }
fn optional_text(value: &Value) -> Result<Option<String>, &'static str> {
    if value.is_null() { Ok(None) } else { Ok(Some(text(value)?.to_owned())) }
}
fn optional_number(value: &Value) -> Result<Option<f64>, &'static str> {
    if value.is_null() { Ok(None) } else { Ok(Some(codec::binary64(value)?)) }
}
fn vector<const N: usize>(value: &Value) -> Result<[f64; N], &'static str> {
    let input = value.as_array().ok_or("invalid-vector")?;
    if input.len() != N { return Err("invalid-vector"); }
    let mut output = [0.0; N];
    for (out, value) in output.iter_mut().zip(input) { *out = codec::binary64(value)?; }
    Ok(output)
}
fn optional_vector<const N: usize>(value: &Value) -> Result<Option<[f64; N]>, &'static str> {
    if value.is_null() { Ok(None) } else { Ok(Some(vector(value)?)) }
}

fn catalog_attributes(value: &Value) -> Result<Vec<Puzzle5dAttribute>, &'static str> {
    value.as_array().ok_or("invalid-attributes")?.iter().map(|row| {
        Ok(Puzzle5dAttribute {
            key: text(&row["key"])?.to_owned(),
            value: text(&row["value"])?.to_owned(),
            definition: optional_text(&row["definition"])?,
            ..Default::default()
        })
    }).collect::<Result<Vec<_>, &'static str>>()
}

/// 📥️ Builds owned candidate rows only; no document or media port is mutated or published.
pub fn prepare_block5d_geometry_catalog(input: &str) -> Result<Puzzle5dKindCatalogs, &'static str> {
    prepare_geometry_catalog(input, BTreeMap::new(), BTreeMap::new())
}

/// 📦️ Maximum byte count for a picked catalog bundle after decoding the picker transport.
pub const GEOMETRY_BUNDLE_FILE_LIMIT: usize = bundle::MAX_BYTES;

/// 🧊️ Resolves archive members into the normal local representation carrier before editing.
pub fn prepare_block5d_geometry_bundle(bytes: &[u8]) -> Result<Puzzle5dKindCatalogs, &'static str> {
    let bundle = bundle::CatalogBundle::decode_inline(bytes, codec::MAX_BYTES)?;
    prepare_geometry_catalog(bundle.catalog, bundle.meshes, BTreeMap::new())
}

/// 📎️ Binds host-staged page roots to the original archive manifest without changing its numeric words.
pub fn prepare_staged_block5d_geometry_catalog(input: &str, assets: &str) -> Result<Puzzle5dKindCatalogs, &'static str> {
    if assets.len() > codec::MAX_BYTES { return Err("catalog-asset-budget-exceeded"); }
    let value = semio_framework_pack_json::parse(assets, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|_| "invalid-catalog-assets")?;
    let entries = value.as_object().ok_or("invalid-catalog-assets")?;
    if entries.is_empty() || entries.len() > bundle::MAX_SOURCES { return Err("invalid-catalog-assets"); }
    let mut staged = BTreeMap::new();
    for (key, value) in entries {
        let slot = key.parse::<usize>().map_err(|_| "invalid-catalog-asset-reference")?;
        if slot >= bundle::MAX_SOURCES || key != &slot.to_string() { return Err("invalid-catalog-asset-reference"); }
        let url = value.as_str().ok_or("invalid-catalog-asset-reference")?;
        let line = url.strip_prefix("semio-blob:").ok_or("invalid-catalog-asset-reference")?;
        let parsed = semio_os_kernel::StoredReference::parse(line);
        let Some([semio_os_kernel::StoredReference::Bytes(reference)]) = parsed.as_deref() else { return Err("invalid-catalog-asset-reference"); };
        if semio_os_kernel::StoredReference::line(&[(*reference).into()]).as_deref() != Some(line) { return Err("invalid-catalog-asset-reference"); }
        staged.insert(slot, url.to_owned());
    }
    prepare_geometry_catalog(input, BTreeMap::new(), staged)
}

fn prepare_geometry_catalog(input: &str, mut meshes: BTreeMap<usize, &[u8]>, mut staged: BTreeMap<usize, String>) -> Result<Puzzle5dKindCatalogs, &'static str> {
    let value = codec::decode(input)?;
    let part = &value["partKind"];
    let planar = &value["presentation2d"];
    let spatial = &value["presentation3d"];
    let mut grips = Vec::with_capacity(value["grips"].as_array().ok_or("invalid-grips")?.len());
    for row in value["grips"].as_array().ok_or("invalid-grips")? {
        grips.push(Puzzle5dGripTemplate {
            id: text(&row["id"])?.to_owned(),
            grip_kind: Some(text(&row["gripKind"])?.to_owned()),
            angle_2d: Some(codec::binary64(&row["angle"])?),
            radius_2d: Some(codec::binary64(&row["radius2d"])?),
            point: vector(&row["position"])?,
            direction: vector(&row["direction"])?,
            radius: Some(codec::binary64(&row["radius3d"])?),
            ..Default::default()
        });
    }
    let mut grip_kinds = Vec::with_capacity(value["gripKinds"].as_array().ok_or("invalid-grip-kinds")?.len());
    for row in value["gripKinds"].as_array().ok_or("invalid-grip-kinds")? {
        grip_kinds.push(Puzzle5dCatalogGripKind {
            id: text(&row["id"])?.to_owned(),
            name: text(&row["name"])?.to_owned(),
            label: Some(text(&row["label"])?.to_owned()),
            color: text(&row["color"])?.to_owned(),
            default_rope_kind: text(&row["defaultRopeKind"])?.to_owned(),
            ..Default::default()
        });
    }
    let rows = value["representations"].as_array().ok_or("invalid-representations")?;
    let attachments = rows.iter().enumerate().map(|(index, row)| {
        let url = row["url"].as_str().unwrap_or_default();
        match bundle::referenced_slot(url)? {
            Some(slot) if slot != index => Err("misplaced-catalog-asset-reference"),
            Some(slot) if staged.contains_key(&slot) => Ok(Some(staged.remove(&slot).expect("slot checked"))),
            _ => bundle::take_referenced_mesh(index, url, &mut meshes)?.map(bundle::mesh_data_url).transpose(),
        }
    }).collect::<Result<Vec<_>, _>>()?;
    if !meshes.is_empty() || !staged.is_empty() { return Err("unreferenced-catalog-asset"); }
    let mut representations = Vec::with_capacity(rows.len());
    for (row, attachment) in rows.iter().zip(attachments) {
        let url = attachment.unwrap_or_else(|| row["url"].as_str().unwrap_or_default().to_owned());
        representations.push(Puzzle5dRepresentation {
            id: text(&row["id"])?.to_owned(),
            name: text(&row["name"])?.to_owned(),
            url,
            tags: row["tags"].as_array().ok_or("invalid-representation-tags")?.iter()
                .map(|tag| text(tag).map(str::to_owned)).collect::<Result<Vec<_>, _>>()?,
            lod: optional_text(&row["lod"])?,
            attributes: catalog_attributes(&row["attributes"])?,
            description: text(&row["description"])?.to_owned(),
            ..Default::default()
        });
    }
    let block_source = if value["blockSource"].is_null() { None } else {
        let context = &value["blockSource"];
        Some(Puzzle5dBlockSource {
            camera2d: vector(&context["camera2d"])?,
            camera3d: vector(&context["camera3d"])?,
            description: text(&context["description"])?.to_owned(),
            variant: optional_text(&context["variant"])?,
            compatibility: context["compatibility"].as_array().ok_or("invalid-compatibility")?.iter().map(|row| {
                Ok(Puzzle5dBlockRule {
                    id: text(&row["id"])?.to_owned(), source: text(&row["source"])?.to_owned(), target: text(&row["target"])?.to_owned(),
                    bidirectional: row["bidirectional"].as_bool().ok_or("invalid-compatibility-direction")?,
                })
            }).collect::<Result<Vec<_>, &'static str>>()?,
        })
    };
    let attributes = catalog_attributes(&value["attributes"])?;
    let authors = value["authors"].as_array().ok_or("invalid-authors")?.iter().map(|row| {
        Ok(Puzzle5dAuthor {
            id: text(&row["id"])?.to_owned(),
            name: text(&row["name"])?.to_owned(),
            email: optional_text(&row["email"])?,
            ..Default::default()
        })
    }).collect::<Result<Vec<_>, &'static str>>()?;
    let part = Puzzle5dCatalogPartKind {
        id: text(&part["id"])?.to_owned(),
        name: text(&part["name"])?.to_owned(),
        label: text(&part["label"])?.to_owned(),
        description: text(&part["description"])?.to_owned(),
        icon: optional_text(&part["icon"])?.unwrap_or_default(),
        unit: optional_text(&part["unit"])?.unwrap_or_default(),
        presentation_2d: Some(Puzzle5dKindPresentation2d {
            shape: optional_text(&planar["shape"])?,
            radius: optional_number(&planar["radius"])?,
            width: optional_number(&planar["width"])?,
            height: optional_number(&planar["height"])?,
            color: optional_text(&planar["color"])?,
            icon_kind: optional_text(&planar["iconKind"])?,
        }),
        presentation_3d: Some(Puzzle5dKindPresentation3d {
            orientation: optional_vector(&spatial["orientation"])?,
            scale: optional_vector(&spatial["scale"])?,
        }),
        grips,
        representations,
        block_source,
        attributes,
        authors,
        ..Default::default()
    };
    Ok(Puzzle5dKindCatalogs { parts: vec![part], grips: grip_kinds, ..Default::default() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn geometry_rope_authority_matches_neutral_vectors() {
        use crate::standards::v1::subsets::any::schema::document_records::{Puzzle5dCatalogFastenerKind, Puzzle5dCatalogRopeKind};
        let fixture = semio_framework_pack_json::parse(include_str!("../🧪️tests/rope-admission.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        for row in fixture["cases"].as_array().unwrap() {
            let mut job = GeometryCatalogImport::default();
            let grip = Puzzle5dCatalogGripKind { default_rope_kind: row["reference"].as_str().unwrap().into(), ..Default::default() };
            job.set_input(Puzzle5dKindCatalogs { grips: vec![grip], ..Default::default() });
            let ropes = row["ropes"].as_array().unwrap().iter().map(|value| Puzzle5dCatalogRopeKind { id: value["id"].as_str().unwrap().into(), default_fastener_kind: value["defaultFastenerKind"].as_str().unwrap().into(), ..Default::default() }).collect();
            let fasteners = row["fasteners"].as_array().unwrap().iter().map(|value| Puzzle5dCatalogFastenerKind { id: value["id"].as_str().unwrap().into(), ..Default::default() }).collect();
            job.set_base(Puzzle5dKindCatalogs { ropes, fasteners, ..Default::default() }, &[]).unwrap();
            let result = loop { match job.validate_rope_turn() { Ok(false) => (), result => break result } };
            assert_eq!(result.is_ok(), row["accepted"].as_bool().unwrap(), "{row}");
        }
    }

    #[test]
    fn staged_catalog_binds_only_canonical_owned_asset_ordinals() {
        let (catalog, _, _) = geometry_bundle_fixture(1);
        let url = format!("semio-blob:{}:1440388b", "a".repeat(64));
        let assets = format!(r#"{{"1":"{url}"}}"#);
        let decoded = prepare_staged_block5d_geometry_catalog(&catalog, &assets).unwrap();
        assert_eq!(decoded.parts[0].representations[1].url, url);
        for invalid in ["{}", r#"{"0":"semio-blob:invalid"}"#, r#"{"01":"semio-blob:invalid"}"#, r#"{"1":"semio-blob:invalid"}"#, r#"{"1":"a","1":"b"}"#] {
            assert!(prepare_staged_block5d_geometry_catalog(&catalog, invalid).is_err(), "{invalid}");
        }
        let extra = format!(r#"{{"1":"{url}","2":"{url}"}}"#);
        assert_eq!(prepare_staged_block5d_geometry_catalog(&catalog, &extra).unwrap_err(), "unreferenced-catalog-asset");
        let wrong = format!(r#"{{"0":"{url}"}}"#);
        assert_eq!(prepare_staged_block5d_geometry_catalog(&catalog, &wrong).unwrap_err(), "missing-catalog-asset");
        let original_blob = catalog.replace(&bundle::reference(1), &url);
        assert_eq!(prepare_staged_block5d_geometry_catalog(&original_blob, &assets).unwrap_err(), "unavailable-catalog-byte-file");
        assert!(prepare_block5d_geometry_catalog(&catalog).is_err());
    }

    #[test]
    fn golden_receiver_preserves_authored_geometry_and_refuses_bad_input() {
        let fixture = semio_framework_pack_json::parse(include_str!("../../../../../../../../../../../🧱️block/🔨️modules/🔀️exchange/🖐️5d/🧪️tests/🔣️catalog-geometry.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let wire = fixture["wire"].to_string();
        let catalog = prepare_block5d_geometry_catalog(&wire).unwrap();
        let part = &catalog.parts[0];
        assert_eq!(part.id, "part-a");
        assert_eq!(part.representations.iter().map(|row| row.id.as_str()).collect::<Vec<_>>(), ["reference", "capsule-shell"]);
        assert!(part.representations[0].url.is_empty());
        assert_eq!(part.representations[1].url, "/mesh/🧊️capsule_J.glb");
        assert_eq!(part.representations[1].tags, ["detail", "müller"]);

        assert_eq!(part.presentation_2d.as_ref().unwrap().width.unwrap().to_bits(), (-0.0f64).to_bits());
        assert_eq!(part.presentation_3d.as_ref().unwrap().scale, Some([2.0, 3.0, 4.0]));
        assert_eq!(part.grips[0].id, "g-asym");
        assert_eq!(part.grips[0].angle_2d, Some(0.3));
        assert_eq!(part.grips[0].radius_2d, Some(11.0));
        assert_eq!(part.grips[0].radius, Some(0.75));
        assert_eq!(catalog.grips[0].name, "Socket");
        assert_eq!(catalog.grips[0].label.as_deref(), Some("Socket A"));
        use crate::standards::v1::subsets::any::schema::mutations::{apply_puzzle5d_mutation, replace_kind_catalogs, Puzzle5dMutation};
        use semio_s_artifact_puzzle_5d_kind_catalogs::standards::v1::subsets::any::schema::kind_catalogs::kind_catalogs_of;
        use pack::snapshot::ArtifactPack;
        let base = crate::Puzzle5dSnapshot::default();
        let event: Puzzle5dMutation = replace_kind_catalogs(Some(catalog.clone()));
        let inverse = <Puzzle5dMutation as protocol::ColdMutation<crate::Puzzle5dSnapshot>>::inverse(&event, &base).unwrap();
        let mut changed = base.clone();
        apply_puzzle5d_mutation(&mut changed, &event).unwrap();
        let reopened = crate::Puzzle5dSnapshot::decode_pack(&changed.encode_pack()).unwrap();
        let restored = kind_catalogs_of(&reopened.kind_catalogs, &reopened.kind_catalogs_extra).unwrap();
        assert_eq!(restored, catalog);
        assert_eq!(restored.parts[0].presentation_2d.as_ref().unwrap().width.unwrap().to_bits(), (-0.0f64).to_bits());
        for event in inverse.iter().rev() { apply_puzzle5d_mutation(&mut changed, event).unwrap(); }
        assert_eq!(changed, base);
        let mut bad = fixture["wire"].clone();
        bad.get_mut("grips").unwrap().as_array_mut().unwrap()[0].as_object_mut().unwrap().insert("gripKind", Value::from("missing"));
        assert_eq!(prepare_block5d_geometry_catalog(&bad.to_string()), Err("unresolved-grip-kind"));
    }
}

#[cfg(any(test, feature = "testkit"))]
pub fn geometry_bundle_fixture(slot: usize) -> (String, Vec<u8>, Vec<u8>) {
    let fixture = semio_framework_pack_json::parse(include_str!("../../../../../../../../../../../🧱️block/🔨️modules/🔀️exchange/🖐️5d/🧪️tests/🔣️catalog-geometry.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let mut wire = fixture["wire"].clone();
    let representations = wire.as_object_mut().unwrap().get_mut("representations").unwrap().as_array_mut().unwrap();
    representations[1].as_object_mut().unwrap().insert("url".into(), Value::from(bundle::reference(1)));
    let catalog = wire.to_string();
    let mesh = bundle::fixture_mesh();
    let archive = bundle::CatalogBundle { catalog: catalog.clone(), meshes: BTreeMap::from([(slot, mesh.clone())]) }
        .encode(codec::MAX_BYTES).unwrap();
    (catalog, mesh, archive)
}

#[cfg(test)]
#[test]
fn block5d_geometry_bundle_restores_only_the_matching_representation() {
    let (catalog, mesh, archive) = geometry_bundle_fixture(1);
    assert_eq!(prepare_block5d_geometry_catalog(&catalog).unwrap_err(), "missing-catalog-asset");
    let decoded = prepare_block5d_geometry_bundle(&archive).unwrap();
    let representations = &decoded.parts[0].representations;
    assert!(representations[0].url.is_empty());
    let encoded = representations[1].url.strip_prefix(bundle::GLB_DATA_PREFIX).unwrap();
    assert_eq!(semio_framework_io_base64::base64_standard_decode(encoded).unwrap(), mesh);
    let fixture = semio_framework_pack_json::parse(include_str!("../../../../../../../../../../../🧱️block/🔨️modules/🔀️exchange/🖐️5d/🧪️tests/🔣️catalog-geometry.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let mut wire = codec::decode(&catalog).unwrap();
    for law in fixture["bundle"]["attachmentBindings"].as_array().unwrap() {
        let slot = law["reference"].as_u64().unwrap() as usize;
        let representations = wire.as_object_mut().unwrap().get_mut("representations").unwrap().as_array_mut().unwrap();
        representations[1].as_object_mut().unwrap().insert("url".into(), Value::from(bundle::reference(slot)));
        let meshes = law["members"].as_array().unwrap().iter().map(|member| (member.as_u64().unwrap() as usize, mesh.clone())).collect();
        let data = bundle::CatalogBundle { catalog: wire.to_string(), meshes }.encode(codec::MAX_BYTES).unwrap();
        let decoded = prepare_block5d_geometry_bundle(&data);
        assert_eq!(decoded.as_ref().err().copied(), law["error"].as_str(), "{law}");
        if let Ok(decoded) = decoded {
            assert_eq!(decoded.parts[0].representations[1].url, format!("{}{}", bundle::GLB_DATA_PREFIX, semio_framework_io_base64::base64_standard_encode(&mesh)));
        }
    }
}
