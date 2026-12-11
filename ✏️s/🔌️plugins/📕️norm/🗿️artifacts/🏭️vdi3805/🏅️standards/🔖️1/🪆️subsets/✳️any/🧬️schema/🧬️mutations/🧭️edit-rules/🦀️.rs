//! 🧭️ The `setField` / `insertItem` / `removeItem` / `applyRemedy` vocabulary of the Vdi3805 editor: which value-tree path raises which concrete kind.

use semio_framework_value::{DslValue, FromValue, ToValue};
use semio_s_plugin_norm_app_surface::{get_value_at_path, set_value_at_path, IdRemoval, InsertItemRule, NormEdit, NormEditRules, SelectorKey, SetFieldRule};
use crate::{change_curve_points::ChangeCurvePoints, change_geometry_parameters::ChangeGeometryParameters, resize_geometry::ResizeGeometry, Vdi3805Mutation};
use semio_s_artifact_norm_vdi3805_model::{CharacteristicCurve, ParametricGeometry, Vdi3805Snapshot};

/// 📚 Every path a Vdi3805 editor edit resolves, one rule per kind that sets, inserts or removes through it.
pub const EDIT_RULES: NormEditRules = NormEditRules {
    set_field_arguments: &[],
    move_item: &[],
    set_field: &[
        SetFieldRule { path: "catalog.products[].configuration", kind: "change-product-configuration", selectors: &[SelectorKey::Id("id")], value: "newConfiguration" },
        SetFieldRule { path: "catalog.file", kind: "change-manufacturer-file", selectors: &[], value: "newManufacturerFile" },
        SetFieldRule { path: "catalog.products[].title", kind: "rename-product", selectors: &[SelectorKey::Id("id")], value: "newTitle" },
        SetFieldRule { path: "correctionAsOf", kind: "change-correction-as-of", selectors: &[], value: "newCorrectionAsOf" },
        SetFieldRule { path: "strictMode", kind: "change-strict-mode", selectors: &[], value: "newStrictMode" },
        SetFieldRule { path: "limits", kind: "change-limits", selectors: &[], value: "newLimits" },
    ],
    insert_item: &[
        InsertItemRule { path: "catalog.products", kind: "add-product", selectors: &[], index: "index", item: "product" },
    ],
    remove_item: &[

    ],
};

/// 🆔️ Every collection of this family removed by row id.
pub const ID_REMOVALS: &[IdRemoval] = &[
        IdRemoval { path: "catalog.products", kind: "remove-product", selectors: &[], id: "id" },
];

/// 🗺️ The leaves of the id-keyed maps `geometry` and `curves`: the dictionaries are objects, not row lists, so their rows are addressed by [`map_setter`] instead of [`EDIT_RULES`]; a leaf write replaces the whole value of the rule's kind (a point's `y` replaces the curve's points).
pub const MAP_SETTERS: &[SetFieldRule] = &[
    SetFieldRule { path: "geometry[].bbox", kind: "resize-geometry", selectors: &[SelectorKey::Id("id")], value: "newBbox" },
    SetFieldRule { path: "geometry[].parameters", kind: "change-geometry-parameters", selectors: &[SelectorKey::Id("id")], value: "newParameters" },
    SetFieldRule { path: "curves[].points", kind: "change-curve-points", selectors: &[SelectorKey::Id("id")], value: "newPoints" },
    SetFieldRule { path: "curves[].points[].y", kind: "change-curve-points", selectors: &[SelectorKey::Id("id")], value: "newPoints" },
];

/// 🗺️ The map setter a `geometry[id=…]` / `curves[id=…]` path falls under and the id of its row.
fn map_setter(path: &str) -> Option<(&'static SetFieldRule, String)> {
    let id = path.split_once("[id=")?.1.split_once(']')?.0.to_owned();
    let mut template = String::new();
    let mut rest = path;
    while let Some((head, tail)) = rest.split_once('[') {
        template.push_str(head);
        template.push_str("[]");
        rest = tail.split_once(']')?.1;
    }
    template.push_str(rest);
    let rule = MAP_SETTERS.iter().filter(|rule| template.strip_prefix(rule.path).is_some_and(|tail| tail.is_empty() || tail.starts_with('.') || tail.starts_with('['))).max_by_key(|rule| rule.path.len())?;
    Some((rule, id))
}

fn edited_row<T: FromValue>(document: &Vdi3805Snapshot, path: &str, value: &DslValue) -> Result<T, String> {
    let mut tree = document.to_value();
    set_value_at_path(&mut tree, path, value.clone())?;
    let row_path = &path[..=path.find(']').ok_or_else(|| format!("path '{path}' has no row selector"))?];
    T::from_value(get_value_at_path(&tree, row_path)?.clone()).map_err(|error| format!("{error:?}"))
}

fn resolve_map_edit(document: &Vdi3805Snapshot, path: &str, value: &DslValue) -> Option<Result<Vec<Vdi3805Mutation>, String>> {
    let (rule, id) = map_setter(path)?;
    Some(match rule.kind {
        "resize-geometry" => edited_row::<ParametricGeometry>(document, path, value).map(|row| vec![Vdi3805Mutation::ResizeGeometry(ResizeGeometry { id, new_bbox: row.bbox })]),
        "change-geometry-parameters" => edited_row::<ParametricGeometry>(document, path, value).map(|row| vec![Vdi3805Mutation::ChangeGeometryParameters(ChangeGeometryParameters { id, new_parameters: row.parameters })]),
        _ => edited_row::<CharacteristicCurve>(document, path, value).map(|row| vec![Vdi3805Mutation::ChangeCurvePoints(ChangeCurvePoints { id, new_points: row.points })]),
    })
}

fn record_field_path(path: &str) -> Option<(&str, usize, usize)> {
    let (id, rest) = path.strip_prefix("catalog.products[id=")?.split_once("].records[")?;
    let (record, rest) = rest.split_once("].fields[")?;
    let field = rest.strip_suffix(']')?;
    Some((id, record.parse().ok()?, field.parse().ok()?))
}

fn resolve_record_edit(document: &Vdi3805Snapshot, path: &str, value: &DslValue) -> Option<Result<Vec<Vdi3805Mutation>, String>> {
    let (id, record_index, field_index) = record_field_path(path)?;
    Some((|| {
        let DslValue::String(value) = value else { return Err("Source field must be text".into()); };
        if value.contains([';', '\n', '\r']) { return Err("Source field contains a record delimiter".into()); }
        let mut products = document.catalog.products.iter().filter(|product| product.id == id);
        let product = products.next().ok_or("Source product not found")?;
        if products.next().is_some() || product.identity.article_number != id || document.catalog.products.iter().filter(|product| product.identity.article_number == id).count() != 1 {
            return Err("Source product identity is ambiguous".into());
        }
        let mut fields = match product.records.get(record_index) {
            Some(record) => record.fields.clone(),
            None if record_index == product.records.len() && field_index == 0 => Vec::new(),
            None => return Err("Source record does not exist".into()),
        };
        if field_index > fields.len() { return Err("Source fields must be appended sequentially".into()); }
        if field_index == fields.len() { fields.push(value.clone()); } else { fields[field_index] = value.clone(); }
        Ok(vec![Vdi3805Mutation::ChangeProductRecords(crate::change_product_records::ChangeProductRecords { id: id.into(), record_index, new_fields: fields })])
    })())
}

/// 🖊️ Whether `path` has an editor setter: a leaf inside a typed rule of [`EDIT_RULES`] or of [`MAP_SETTERS`].
pub fn can_set_field(path: &str) -> bool {
    EDIT_RULES.can_set_field(path) || map_setter(path).is_some() || record_field_path(path).is_some()
}

/// 🎯️ Resolves an editor edit into concrete kind mutations: the `geometry[id=…]` and `curves[id=…]` rows of the id-keyed maps first, then row-id removals, then every other path through [`EDIT_RULES`].
pub fn resolve_edit(document: &Vdi3805Snapshot, edit: &NormEdit) -> Result<Vec<Vdi3805Mutation>, String> {
    if let NormEdit::SetField { path, value } = edit {
        if let Some(resolved) = resolve_record_edit(document, path, value) { return resolved; }
        if let Some(resolved) = resolve_map_edit(document, path, value) {
            return resolved;
        }
    }
    EDIT_RULES.resolve_with_id_removals(ID_REMOVALS, document, edit)
}
