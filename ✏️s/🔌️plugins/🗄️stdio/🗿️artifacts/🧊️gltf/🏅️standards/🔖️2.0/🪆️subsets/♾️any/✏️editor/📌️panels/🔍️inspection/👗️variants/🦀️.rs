//! 👗️ Managing material variants and assigning a material to each primitive per variant.

use super::*;
use crate::editor::gltf::commands::variants::material_in;
use crate::viewer::gltf::surface::view::variant_names;

/// 📇️ Rename and remove for each variant, and adding one.
pub(super) fn manage_rows(document: &GltfDocument, locale: Locale) -> Vec<Row> {
    let mut rows = Vec::new();
    for (at, name) in variant_names(document).into_iter().enumerate() {
        let id = format!("variant-{at}");
        rows.push(input(format!("{id}.name"), format!("{} {at}: {}", text(locale, "Variant", "Variante"), text(locale, "name", "Name")), InputKind::Text, name.clone(), "gltfSetProperty", vec![("id", id.clone()), ("field", "name".into())]));
        rows.push(button(locale, format!("{id}.remove"), &format!("Remove variant {name}"), &format!("Variante {name} entfernen"), "gltfSetProperty", vec![("id", id), ("field", "remove".into())]));
    }
    rows.push(button(locale, "variant.add", "Add material variant", "Materialvariante hinzufügen", "gltfSetProperty", vec![("id", "variant-0".into()), ("field", "add".into())]));
    rows
}

/// 🎨️ The variants and, per primitive of mesh `mesh` and variant, the material shown.
pub(super) fn primitive_rows(document: &GltfDocument, mesh: usize, locale: Locale) -> Vec<Row> {
    let Some(record) = document.meshes.get(mesh) else { return Vec::new() };
    let mut rows = manage_rows(document, locale);
    let material = |at: usize| document.materials.get(at).and_then(|material| material.name.clone()).unwrap_or_else(|| format!("{} {at}", text(locale, "Material", "Material")));
    for (at, primitive) in record.primitives.iter().enumerate() {
        for (variant, name) in variant_names(document).into_iter().enumerate() {
            let args = vec![("id", format!("variant-{variant}")), ("field", "material".into()), ("mesh", mesh.to_string()), ("primitive", at.to_string())];
            let caption = format!("{} {at}, {name}: {}", text(locale, "Primitive", "Primitiv"), text(locale, "material", "Material"));
            rows.extend(picker(locale, format!("variant.{variant}.primitive.{at}"), caption, material_in(primitive, variant), document.materials.len(), material, text(locale, "Unchanged", "Unverändert"), "gltfSetProperty", args));
        }
    }
    rows
}
