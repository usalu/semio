//! 🔁️ The editor's import and export actions over the interchange codecs: each import is one history entry.

use super::*;
use std::borrow::Cow;
use std::collections::BTreeSet;
use crate::schema::snapshot::{mesh_source_id, ContainerShape3d, MeshChildGeometryError, SemioMeshSnapshot, Shape3d};
use crate::scene::ViewerChildMesh;
use crate::viewer::nest3d::children::viewer_mesh;
use store::os_store::artifact_child::ArtifactChild;
use semio_plugin::ChildContentView;
use crate::io::export;
use crate::io::import::{self, ImportError, ImportOptions};
use crate::io::mesh_formats::{self, Locale as Language};
use crate::schema::mutations::create_container::CreateContainer;
use crate::schema::mutations::replace_content::ReplaceContent;

fn language(token: &str, locale: Option<Locale>) -> Result<Language, Fault> {
    match (token, locale) {
        ("en", _) | ("", Some(Locale::En)) => Ok(Language::En),
        ("de", _) | ("", Some(Locale::De)) => Ok(Language::De),
        _ => Err(refusal("nest3d.value.invalid", "name the language: en or de")),
    }
}

/// ♻️ One entry replacing the whole document, nothing when it already is `next`.
pub fn replace(document: &Nest3dSnapshot, next: Nest3dSnapshot) -> Vec<Nest3dMutation> {
    if next == *document {
        return Vec::new();
    }
    vec![Nest3dMutation::ReplaceContent(ReplaceContent { content: next })]
}

/// 📥️ `json` replaces the document; `stl` (text or base64 bytes) and `obj` add one part with `quantity` copies, `scale` millimetres per file unit.
pub fn import(document: &Nest3dSnapshot, format: &str, content: &str, id: &str, quantity: u64, scale: f64, locale: Option<Locale>) -> Result<Vec<Nest3dMutation>, Fault> {
    let decode: fn(&[u8], &ImportOptions) -> Result<Part3d, ImportError> = match format {
        "json" => {
            let next: Nest3dSnapshot = semio_framework_pack_json::from_json_str(content, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|_| refusal("nest3d.import.refused", "the file is not a packing document"))?;
            next.validate().map_err(|message| refusal("nest3d.document.invalid", message))?;
            return Ok(replace(document, next));
        }
        "stl" => import::stl::deserialize,
        "obj" => import::obj::deserialize,
        _ => return Err(refusal("nest3d.import.refused", "the format is json, stl or obj")),
    };
    let binary = (format == "stl").then(|| base64_codec::base64_standard_decode(content.trim()).ok()).flatten();
    let options = ImportOptions { id: import::free_part_id(document, id), label: None, quantity: super::dispatch_commands::inventory_create_quantity(quantity, locale)?, scale };
    let part = decode(binary.as_deref().unwrap_or(content.as_bytes()), &options).map_err(|error| refusal("nest3d.import.refused", language("", locale).map_or_else(|_| error.to_string(), |language| error.message(language))))?;
    Ok(vec![Nest3dMutation::CreatePart(CreatePart { part, placements: Vec::new(), counterpart_sources: Vec::new(), reservations: Vec::new() })])
}

/// 🎯️ Imports an STL or OBJ as an additional mesh target in one history entry.
pub fn import_target(document: &Nest3dSnapshot, format: &str, content: &str, id: &str, quantity: u64, scale: f64, locale: Option<Locale>) -> Result<Vec<Nest3dMutation>, Fault> {
    let parse = match format {
        "stl" => mesh_formats::import_stl,
        "obj" => mesh_formats::import_obj,
        _ => return Err(refusal("nest3d.import.refused", "Use STL or OBJ for a mesh target. / Verwenden Sie STL oder OBJ für ein Netzziel.")),
    };
    let id = import::free_container_id(document, id);
    let refused = |error: ImportError| {
        let message = match locale {
            Some(Locale::En) => error.message(Language::En),
            Some(Locale::De) => error.message(Language::De),
            None => format!("{} / {}", error.message(Language::En), error.message(Language::De)),
        };
        refusal("nest3d.import.refused", message)
    };
    let limit = semio_s_plugin_nest_spatial::problem::INSTANCE_LIMIT;
    let stock = document.containers.iter().fold(0_u64, |total, container| total.saturating_add(u64::from(container.quantity)));
    if quantity == 0 || quantity > limit.saturating_sub(stock) {
        let message = match locale {
            Some(Locale::En) => format!("Add at least one target copy and keep the total at or below {limit}."),
            Some(Locale::De) => format!("Fügen Sie mindestens eine Zielkopie hinzu. Insgesamt sind höchstens {limit} möglich."),
            None => format!("Add at least one target copy, up to {limit} in total. / Mindestens eine Zielkopie hinzufügen, höchstens {limit} insgesamt."),
        };
        return Err(refusal("nest3d.import.refused", message));
    }
    let options = ImportOptions { id, label: None, quantity: quantity as u32, scale };
    let binary = (format == "stl").then(|| base64_codec::base64_standard_decode(content.trim()).ok()).flatten();
    let mesh = parse(binary.as_deref().unwrap_or(content.as_bytes())).map_err(|error| refused(error.into()))?;
    let container = import::container_from_mesh(mesh, &options).map_err(refused)?;
    Ok(vec![Nest3dMutation::CreateContainer(CreateContainer { container, placements: Vec::new(), counterpart_sources: Vec::new() })])
}

fn export_layout<'a>(document: &'a Nest3dSnapshot, include_targets: bool, captured: impl Fn(&str, &ArtifactChild<SemioMeshSnapshot>) -> Option<ViewerChildMesh>) -> Result<Cow<'a, Nest3dSnapshot>, export::ExportError> {
    if !document.parts.iter().any(|part| matches!(part.shape, Shape3d::MeshChild { .. }))
        && !(include_targets && document.containers.iter().any(|target| matches!(target.shape, ContainerShape3d::MeshChild { .. })))
    {
        return Ok(Cow::Borrowed(document));
    }
    let parts: BTreeSet<_> = document.placements.iter().map(|row| row.part_id.as_str()).collect();
    let targets: BTreeSet<_> = if include_targets { document.placements.iter().map(|row| row.container_id.as_str()).collect() } else { BTreeSet::new() };
    let mut resolved = Cow::Borrowed(document);
    let resolve = |slot, id: &str, child: &ArtifactChild<SemioMeshSnapshot>| {
        captured(slot, child)
            .ok_or_else(|| export::ExportError::MeshChild { id: id.into(), reason: MeshChildGeometryError::Absent })
    };
    for (index, part) in document.parts.iter().enumerate().filter(|(_, part)| parts.contains(part.id.as_str())) {
        if let Shape3d::MeshChild { child } = &part.shape {
            let mesh = resolve("parts", &part.id, child)?;
            resolved.to_mut().parts[index].shape = Shape3d::Mesh { positions: mesh.positions, indices: mesh.indices };
        }
    }
    for (index, target) in document.containers.iter().enumerate().filter(|(_, target)| targets.contains(target.id.as_str())) {
        if let ContainerShape3d::MeshChild { child, scale } = &target.shape {
            let mesh = resolve("containers", &target.id, child)?;
            let source_id = mesh_source_id(&mesh.positions, &mesh.indices);
            resolved.to_mut().containers[index].shape = ContainerShape3d::Mesh { positions: mesh.positions, indices: mesh.indices, source_id, scale: *scale };
        }
    }
    Ok(resolved)
}

/// 📤️ `(file name, media type, content, encoding)` of the layout as `json`, `stl`, `stl-ascii`, `obj`, `3mf`, `csv`, `report-json` or `txt`.
pub fn export_document(document: &Nest3dSnapshot, children: Option<&ChildContentView>, format: &str, token: &str, locale: Option<Locale>) -> Result<(String, &'static str, String, Option<String>), Fault> {
    let refused = |error: export::ExportError| refusal("nest3d.export.refused", language(token, locale).map_or_else(|_| error.to_string(), |language| error.message(language)));
    let binary = |bytes: Vec<u8>| (base64_codec::base64_standard_encode(bytes), Some("base64".to_string()));
    let plain = |data: String| (data, None);
    let captured = |slot: &str, child: &ArtifactChild<SemioMeshSnapshot>| children.and_then(|children| viewer_mesh(children, slot, child));
    let layout = match format {
        "csv" => export_layout(document, false, captured).map_err(refused)?,
        "stl" | "stl-ascii" | "obj" | "3mf" | "report-json" | "txt" => export_layout(document, true, captured).map_err(refused)?,
        _ => Cow::Borrowed(document),
    };
    let (name, mime, (data, encoding)) = match format {
        "" | "json" => ("packing.json", "application/json", plain(semio_framework_pack_json::to_json_string(document))),
        "stl" => ("packing.stl", "model/stl", binary(export::stl::serialize(&layout).map_err(refused)?)),
        "stl-ascii" => ("packing.stl", "model/stl", plain(export::stl::serialize_ascii(&layout).map_err(refused)?)),
        "obj" => ("packing.obj", "model/obj", plain(export::obj::serialize(&layout).map_err(refused)?)),
        "3mf" => ("packing.3mf", "model/3mf", binary(export::threemf::serialize(&layout).map_err(refused)?)),
        "csv" => ("packing-list.csv", "text/csv", plain(export::csv::serialize(&layout, language(token, locale)?).map_err(refused)?)),
        "report-json" => ("packing-report.json", "application/json", plain(export::json::serialize(&layout).map_err(refused)?)),
        "txt" => ("packing-report.txt", "text/plain", plain(export::txt::serialize(&layout, language(token, locale)?).map_err(refused)?)),
        _ => return Err(refusal("nest3d.export.refused", "the format is json, stl, stl-ascii, obj, 3mf, csv, report-json or txt")),
    };
    Ok((name.into(), mime, data, encoding))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::snapshot::{Container3d, Placement3d};

    #[test]
    fn layout_exports_resolve_only_geometry_used_by_the_format() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../👁️viewer/🖼️scene/🧪️tests/🧫️fixtures/linked-mesh-report.json")).unwrap();
        let child = || semio_framework_pack_json::from_json_str(r#"{"childId":"mesh","target":{"artifactId":"mesh","dialect":{"artifactKind":"s.stdio.semio","standard":"v1","subset":"mesh"}}}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let document = Nest3dSnapshot {
            parts: ["used", "waiting"].map(|id| Part3d { id: id.into(), quantity: 1, shape: Shape3d::MeshChild { child: child() }, ..Default::default() }).into(),
            containers: vec![Container3d { id: "target".into(), quantity: 1, shape: ContainerShape3d::MeshChild { child: child(), scale: [1.0; 3] }, ..Default::default() }],
            placements: vec![Placement3d { part_id: "used".into(), container_id: "target".into(), ..Default::default() }],
            ..Default::default()
        };
        let mesh = |scale: f64| ViewerChildMesh {
            revision: [1; 32],
            positions: fixture["positions"].as_array().unwrap().iter().map(|value| scale * value.as_f64().unwrap()).collect(),
            indices: serde_json::from_value(fixture["indices"].clone()).unwrap(),
        };
        assert!(export_document(&document, Some(&ChildContentView::EMPTY), "json", "en", None).unwrap().2.contains("meshChild"));
        assert!(export_document(&document, Some(&ChildContentView::EMPTY), "obj", "en", None).is_err());
        let only_part = |slot: &str, _: &ArtifactChild<SemioMeshSnapshot>| (slot == "parts").then(|| mesh(1.0));
        let list = export_layout(&document, false, only_part).unwrap();
        assert!((export::placed_items(&list).unwrap()[0].volume - fixture["expectedVolume"].as_f64().unwrap()).abs() < 1e-10);
        assert!(matches!(list.parts[1].shape, Shape3d::MeshChild { .. }));
        assert!(export_layout(&document, true, only_part).is_err());
        let layout = export_layout(&document, true, |slot, _| Some(mesh(if slot == "parts" { 1.0 } else { fixture["containerScale"].as_f64().unwrap() }))).unwrap();
        assert!(export::obj::serialize(&layout).unwrap().contains("used:0@target:0"));
        assert!(matches!(document.containers[0].shape, ContainerShape3d::MeshChild { .. }));
    }
}
