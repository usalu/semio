//! 👗️ Editing `KHR_materials_variants`: the variant names of the document and the material each primitive shows per variant.

use super::extensions::without_member;
use super::records::{member, with_member};
use super::{index_arg, string, Fault, GltfMutation};
use crate::viewer::gltf::surface::faults::refuse;
use crate::viewer::gltf::surface::view::variant_names;
use semio_framework_value::DslValue;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::*;
use semio_s_artifact_stdio_gltf_mutations::standards::v2_0::subsets::any::schema::mutations as kinds;

pub const VARIANTS: &str = "KHR_materials_variants";

fn list<'a>(extensions: Option<&'a GltfJson>, key: &str) -> &'a [GltfJson] {
    match extensions.and_then(|extensions| member(extensions, VARIANTS)).and_then(|extension| member(extension, key)) {
        Some(GltfJson::Array(values)) => values,
        _ => &[],
    }
}

fn indices(mapping: &GltfJson) -> Vec<usize> {
    match member(mapping, "variants") {
        Some(GltfJson::Array(values)) => values.iter().filter_map(|value| if let GltfJson::Number(index) = value { Some(*index as usize) } else { None }).collect(),
        _ => Vec::new(),
    }
}

fn shows(mapping: &GltfJson, material: usize) -> bool {
    matches!(member(mapping, "material"), Some(GltfJson::Number(value)) if *value as usize == material)
}

fn listed(mapping: &GltfJson, variants: &[usize]) -> GltfJson {
    with_member(Some(mapping), "variants", GltfJson::Array(variants.iter().map(|index| GltfJson::Number(*index as f64)).collect()))
}

/// 🎨️ The material `primitive` shows in `variant`, `None` when the variant keeps the primitive's own.
pub fn material_in(primitive: &GltfPrimitive, variant: usize) -> Option<usize> {
    list(primitive.extensions.as_ref(), "mappings").iter().find(|mapping| indices(mapping).contains(&variant)).and_then(|mapping| match member(mapping, "material") {
        Some(GltfJson::Number(value)) => Some(*value as usize),
        _ => None,
    })
}

fn remapped(mesh: usize, primitive: usize, current: Option<&GltfJson>, mappings: Vec<GltfJson>) -> Option<GltfMutation> {
    use kinds::change_primitive_extension_data::{mutation, GltfChangePrimitiveExtensionDataPayload, GltfDataPresence};
    let next = if mappings.is_empty() { without_member(current, VARIANTS) } else { Some(with_member(current, VARIANTS, with_member(current.and_then(|extensions| member(extensions, VARIANTS)), "mappings", GltfJson::Array(mappings)))) };
    (next.as_ref() != current).then(|| mutation(GltfChangePrimitiveExtensionDataPayload { mesh, primitive, data: next.map_or(GltfDataPresence::Absent, |value| GltfDataPresence::Present { value }) }))
}

/// 📋️ Stores the variant records of the document and keeps the extension declaration in step.
fn stored(document: &GltfDocument, variants: Vec<GltfJson>, mut mutations: Vec<GltfMutation>) -> Vec<GltfMutation> {
    let current = document.extensions.as_ref();
    let used = document.extensions_used.iter().any(|name| name == VARIANTS);
    let empty = variants.is_empty();
    let next = if empty { without_member(current, VARIANTS) } else { Some(with_member(current, VARIANTS, with_member(current.and_then(|extensions| member(extensions, VARIANTS)), "variants", GltfJson::Array(variants)))) };
    if next.as_ref() != current {
        if !empty && !used {
            mutations.insert(0, kinds::add_used_extension::mutation(kinds::add_used_extension::GltfDeclareUsedExtensionPayload { extension: VARIANTS.to_string(), position: document.extensions_used.len() }));
        }
        mutations.push(kinds::change_document_extension_data::mutation(kinds::change_document_extension_data::GltfChangeDocumentExtensionDataPayload { data: next }));
    }
    if empty && used {
        if document.extensions_required.iter().any(|name| name == VARIANTS) {
            mutations.push(kinds::remove_required_extension::mutation(kinds::remove_required_extension::GltfUnrequireExtensionPayload { extension: VARIANTS.to_string() }));
        }
        mutations.push(kinds::remove_used_extension::mutation(kinds::remove_used_extension::GltfWithdrawUsedExtensionPayload { extension: VARIANTS.to_string() }));
    }
    mutations
}

/// 👗️ Adds, renames or removes variant `variant`, or assigns (`none` or blank clears) the material a primitive shows in it.
pub fn change(document: &GltfDocument, variant: usize, field: &str, args: &DslValue) -> Result<Vec<GltfMutation>, Fault> {
    let mut variants = list(document.extensions.as_ref(), "variants").to_vec();
    let names = variant_names(document);
    let existing = || (variant < variants.len()).then_some(variant).ok_or_else(|| refuse("the number names no entry"));
    match field {
        "add" => {
            let name = (variants.len() + 1..).map(|number| format!("Variant {number}")).find(|name| !names.contains(name)).unwrap_or_default();
            variants.push(GltfJson::Object(vec![("name".to_string(), GltfJson::String(name))]));
            Ok(stored(document, variants, Vec::new()))
        }
        "name" => {
            let at = existing()?;
            let name = string(args, "value").map(str::trim).filter(|name| !name.is_empty()).ok_or_else(|| refuse("a name is required"))?;
            if names.iter().enumerate().any(|(other, entry)| other != at && entry == name) {
                return Err(refuse("the name is already in use"));
            }
            variants[at] = with_member(Some(&variants[at]), "name", GltfJson::String(name.to_string()));
            Ok(stored(document, variants, Vec::new()))
        }
        "remove" => {
            let at = existing()?;
            variants.remove(at);
            let mut mutations = Vec::new();
            for (mesh, record) in document.meshes.iter().enumerate() {
                for (primitive, entry) in record.primitives.iter().enumerate() {
                    let mappings = list(entry.extensions.as_ref(), "mappings")
                        .iter()
                        .filter_map(|mapping| {
                            let rest: Vec<usize> = indices(mapping).into_iter().filter(|index| *index != at).map(|index| index - usize::from(index > at)).collect();
                            (!rest.is_empty()).then(|| listed(mapping, &rest))
                        })
                        .collect();
                    mutations.extend(remapped(mesh, primitive, entry.extensions.as_ref(), mappings));
                }
            }
            Ok(stored(document, variants, mutations))
        }
        "material" => {
            existing()?;
            let material = if string(args, "value") == Some("none") { None } else { index_arg(args, "value")? };
            if material.is_some_and(|material| material >= document.materials.len()) {
                return Err(refuse("a material is required"));
            }
            let (Some(mesh), Some(primitive)) = (index_arg(args, "mesh")?, index_arg(args, "primitive")?) else { return Err(refuse("select a mesh to assign the material to")) };
            let entry = document.meshes.get(mesh).and_then(|mesh| mesh.primitives.get(primitive)).ok_or_else(|| refuse("the number names no entry"))?;
            let mut mappings: Vec<GltfJson> = list(entry.extensions.as_ref(), "mappings")
                .iter()
                .filter_map(|mapping| {
                    let rest: Vec<usize> = indices(mapping).into_iter().filter(|index| *index != variant).collect();
                    (!rest.is_empty() || material.is_some_and(|material| shows(mapping, material))).then(|| listed(mapping, &rest))
                })
                .collect();
            if let Some(material) = material {
                let at = mappings.iter().position(|mapping| shows(mapping, material)).unwrap_or_else(|| {
                    mappings.push(GltfJson::Object(vec![("material".to_string(), GltfJson::Number(material as f64))]));
                    mappings.len() - 1
                });
                let mut shown = indices(&mappings[at]);
                shown.push(variant);
                shown.sort_unstable();
                mappings[at] = listed(&mappings[at], &shown);
            }
            Ok(remapped(mesh, primitive, entry.extensions.as_ref(), mappings).into_iter().collect())
        }
        _ => Err(refuse("unknown variant field")),
    }
}
