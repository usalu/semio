//! 🧭️ The `setField` / `insertItem` / `removeItem` / `applyRemedy` vocabulary of the Vdi3805 editor: which value-tree path raises which concrete kind.

use semio_framework_value::{DslValue, FromValue, ToValue};
use semio_s_plugin_norm_app_surface_live_core::{get_value_at_path, parse_path, resolve_list_index, set_value_at_path, IdRemoval, InsertItemRule, NormEdit, NormEditRules, PathSegment, SelectorKey, SetFieldRule};
use crate::{add_curve::AddCurve, add_geometry::AddGeometry, add_geometry_connection::AddGeometryConnection, add_product::AddProduct, change_catalog_extensions::ChangeCatalogExtensions, change_curve_points::ChangeCurvePoints, change_edition_profile::ChangeEditionProfile, change_geometry_parameters::ChangeGeometryParameters, change_manufacturer_file::ChangeManufacturerFile, change_product_configuration::ChangeProductConfiguration, change_product_records::ChangeProductRecords, change_record_extensions::ChangeRecordExtensions, change_stated_zero::ChangeStatedZero, remove_curve::RemoveCurve, remove_edition_profile::RemoveEditionProfile, remove_geometry::RemoveGeometry, remove_geometry_connection::RemoveGeometryConnection, remove_product::RemoveProduct, remove_stated_zero::RemoveStatedZero, rename_product::RenameProduct, resize_geometry::ResizeGeometry, Vdi3805Mutation};
use semio_s_artifact_norm_vdi3805_model::{attributes_from_records, map_id_refusal, AccessoryLink, CatalogueProduct, CompositionLink, Configuration, ConnectionPoint, CurvePoint, EditionProfileChoice, ExtensionBag, GenericAttribute, ManufacturerFile, NativeRecord, ParametricGeometry, Vdi3805Snapshot, SHEET_ENTRIES, ZERO_PATHS};
use semio_s_plugin_norm_compliance::{restated, stated_entry, statement_edit, STATED_ZERO_FIELD, LocalizedCopy, LocalizedText, StatementEdit};
use std::collections::BTreeSet;

/// 📚 Every path a Vdi3805 editor edit resolves, one rule per kind that sets, inserts or removes through it.
pub const EDIT_RULES: NormEditRules = NormEditRules {
    set_field_arguments: &[],
    move_item: &[],
    set_field: &[
        SetFieldRule { path: "catalog.products[].configuration", kind: "change-product-configuration", selectors: &[SelectorKey::Id("id")], value: "newConfiguration" },
        SetFieldRule { path: "catalog.file", kind: "change-manufacturer-file", selectors: &[], value: "newManufacturerFile" },
        SetFieldRule { path: "catalog.products[].title", kind: "rename-product", selectors: &[SelectorKey::Id("id")], value: "newTitle" },
        SetFieldRule { path: "catalog.extensions", kind: "change-catalog-extensions", selectors: &[], value: "newExtensions" },
        SetFieldRule { path: "catalog.products[].records[].extensions", kind: "change-record-extensions", selectors: &[SelectorKey::Id("id"), SelectorKey::Index("recordIndex")], value: "newExtensions" },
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

/// 🗺️ The id-keyed maps of the document: objects, not row lists, so [`address`] names their rows by key.
const MAPS: [&str; 3] = ["geometry", "curves", "editionProfile"];

/// 🖊️ Every leaf the resolver itself writes, because its rows are map entries or because one edit takes several kinds.
const ROW_LEAVES: &[&str] = &[
    "catalog.products[].id",
    "catalog.products[].identity",
    "catalog.products[].title",
    "catalog.products[].sheet",
    "catalog.products[].configuration",
    "catalog.products[].accessories",
    "catalog.products[].components",
    "geometry[].id",
    "geometry[].bbox",
    "geometry[].connections",
    "geometry[].parameters",
    "curves[].id",
    "curves[].xUnit",
    "curves[].yUnit",
    "curves[].points",
    "editionProfile[]",
];

/// 🧺️ Every nested list that gains and loses rows; the edited list is written through the setter of its leaf.
const LISTS: &[&str] = &[
    "catalog.products[].title",
    "catalog.products[].configuration.functionRefs",
    "catalog.products[].configuration.attributes.entries",
    "catalog.products[].accessories",
    "catalog.products[].components",
    "geometry[].connections",
    "curves[].points",
];

/// 🧭️ A parsed path whose map rows are keyed selectors, with its `[]` template.
struct Address {
    segments: Vec<PathSegment>,
    template: String,
}

fn address(path: &str) -> Option<Address> {
    let mut segments = parse_path(path).ok()?;
    if matches!(segments.first(), Some(PathSegment::Field(map)) if MAPS.contains(&map.as_str())) {
        if let Some(PathSegment::Field(key)) = segments.get(1).cloned() {
            segments[1] = PathSegment::Id(key);
        }
    }
    let template = rendered(&segments, |_| "[]".into());
    Some(Address { segments, template })
}

fn rendered(segments: &[PathSegment], selector: impl Fn(&PathSegment) -> String) -> String {
    segments.iter().fold(String::new(), |path, segment| match segment {
        PathSegment::Field(name) if path.is_empty() => name.clone(),
        PathSegment::Field(name) => format!("{path}.{name}"),
        _ => path + &selector(segment),
    })
}

fn path_of(segments: &[PathSegment]) -> String {
    rendered(segments, |segment| match segment {
        PathSegment::Index(index) => format!("[{index}]"),
        PathSegment::Id(id) => format!("[id={id}]"),
        PathSegment::Field(name) => name.clone(),
    })
}

fn within(template: &str, leaf: &str) -> bool {
    template.strip_prefix(leaf).is_some_and(|tail| tail.is_empty() || tail.starts_with('.') || tail.starts_with('['))
}

fn row_key(address: &Address) -> Result<&str, String> {
    match address.segments.get(1) {
        Some(PathSegment::Id(id)) => Ok(id),
        _ => Err(format!("'{}' needs a row key", path_of(&address.segments))),
    }
}

fn edited<T: ToValue + FromValue>(row: &T, segments: &[PathSegment], value: &DslValue) -> Result<T, String> {
    let mut tree = row.to_value();
    set_value_at_path(&mut tree, &path_of(segments), value.clone())?;
    T::from_value(tree).map_err(|error| error.to_string())
}

/// 🔖️ Selects the edition profile of a sheet; an empty choice removes the selection.
fn edition_edit(sheet: &str, value: &DslValue) -> Result<Vec<Vdi3805Mutation>, String> {
    if !SHEET_ENTRIES.iter().any(|entry| entry.id.part_str() == sheet) {
        return Err(format!("VDI 3805 has no sheet '{sheet}'"));
    }
    let sheet = sheet.to_owned();
    if matches!(value, DslValue::Null) || matches!(value, DslValue::String(choice) if choice.is_empty()) {
        return Ok(vec![Vdi3805Mutation::RemoveEditionProfile(RemoveEditionProfile { sheet })]);
    }
    let new_choice = EditionProfileChoice::from_value(value.clone()).map_err(|error| error.to_string())?;
    Ok(vec![Vdi3805Mutation::ChangeEditionProfile(ChangeEditionProfile { sheet, new_choice })])
}

fn repeats<'a>(mut ids: impl Iterator<Item = &'a str>) -> bool {
    let mut seen = BTreeSet::new();
    !ids.all(|id| seen.insert(id))
}

/// 🔌️ The connection kinds that turn `row` into `next`; the whole geometry is replaced when a repeated id leaves a connection without an address.
fn connection_edit(id: &str, row: &ParametricGeometry, next: ParametricGeometry) -> Vec<Vdi3805Mutation> {
    if repeats(row.connections.iter().map(|point| point.id.as_str())) || repeats(next.connections.iter().map(|point| point.id.as_str())) {
        return geometry_replacement(id, next);
    }
    let mut steps = Vec::new();
    let mut held = row.connections.clone();
    for point in &row.connections {
        if !next.connections.iter().any(|kept| kept.id == point.id) {
            held.retain(|other| other.id != point.id);
            steps.push(Vdi3805Mutation::RemoveGeometryConnection(RemoveGeometryConnection { id: id.into(), connection_id: point.id.clone() }));
        }
    }
    for (index, connection) in next.connections.into_iter().enumerate() {
        if held.get(index) != Some(&connection) {
            held.retain(|other| other.id != connection.id);
            held.insert(index, connection.clone());
            steps.push(Vdi3805Mutation::AddGeometryConnection(AddGeometryConnection { id: id.into(), connection, index: Some(index) }));
        }
    }
    steps
}

fn geometry_replacement(id: &str, geometry: ParametricGeometry) -> Vec<Vdi3805Mutation> {
    vec![Vdi3805Mutation::RemoveGeometry(RemoveGeometry { id: id.into() }), Vdi3805Mutation::AddGeometry(AddGeometry { geometry })]
}

fn usable_id(id: &str) -> Result<(), String> {
    map_id_refusal(id).map_or(Ok(()), |reason| Err(format!("{} / {}", reason.en, reason.de)))
}

fn geometry_edit(document: &Vdi3805Snapshot, address: &Address, value: &DslValue) -> Result<Vec<Vdi3805Mutation>, String> {
    let id = row_key(address)?.to_owned();
    let row = document.geometry.get(&id).ok_or_else(|| format!("unknown geometry '{id}'"))?;
    let next = match &address.segments[2..] {
        [PathSegment::Field(facet), PathSegment::Field(name)] if facet == "parameters" => {
            let mut next = row.clone();
            next.parameters.cold_insert(name.clone(), f64::from_value(value.clone()).map_err(|error| error.to_string())?);
            next
        }
        segments => edited(row, segments, value)?,
    };
    Ok(if within(&address.template, "geometry[].bbox") {
        vec![Vdi3805Mutation::ResizeGeometry(ResizeGeometry { id, new_bbox: next.bbox })]
    } else if within(&address.template, "geometry[].parameters") {
        vec![Vdi3805Mutation::ChangeGeometryParameters(ChangeGeometryParameters { id, new_parameters: next.parameters })]
    } else if within(&address.template, "geometry[].connections") {
        connection_edit(&id, row, next)
    } else {
        usable_id(&next.id)?;
        geometry_replacement(&id, next)
    })
}

fn curve_edit(document: &Vdi3805Snapshot, address: &Address, value: &DslValue) -> Result<Vec<Vdi3805Mutation>, String> {
    let id = row_key(address)?.to_owned();
    let curve = edited(document.curves.get(&id).ok_or_else(|| format!("unknown curve '{id}'"))?, &address.segments[2..], value)?;
    Ok(if within(&address.template, "curves[].points") {
        vec![Vdi3805Mutation::ChangeCurvePoints(ChangeCurvePoints { id, new_points: curve.points })]
    } else {
        usable_id(&curve.id)?;
        vec![Vdi3805Mutation::RemoveCurve(RemoveCurve { id }), Vdi3805Mutation::AddCurve(AddCurve { curve })]
    })
}

fn held_elsewhere(document: &Vdi3805Snapshot, position: usize, article: &str) -> bool {
    document.catalog.products.iter().enumerate().any(|(index, product)| index != position && product.identity.article_number == article)
}

fn product_replacement(id: String, product: CatalogueProduct, position: usize) -> Vec<Vdi3805Mutation> {
    vec![Vdi3805Mutation::RemoveProduct(RemoveProduct { id }), Vdi3805Mutation::AddProduct(AddProduct { product, index: Some(position) })]
}

/// 📍️ The position of the addressed product; the kinds name products by article number, so a shared number has no address.
fn product_position(document: &Vdi3805Snapshot, selector: &PathSegment) -> Result<usize, String> {
    let products = &document.catalog.products;
    let position = match selector {
        PathSegment::Index(index) => Some(*index).filter(|index| *index < products.len()),
        PathSegment::Id(id) => {
            let mut rows = products.iter().enumerate().filter(|(_, product)| product.id == *id).map(|(index, _)| index);
            let first = rows.next();
            if rows.next().is_some() {
                return Err(format!("several products have the id '{id}'"));
            }
            first
        }
        PathSegment::Field(_) => None,
    }
    .ok_or("unknown product")?;
    let article = &products[position].identity.article_number;
    if held_elsewhere(document, position, article) {
        return Err(format!("several products have the article number '{article}'"));
    }
    Ok(position)
}

fn product_edit(document: &Vdi3805Snapshot, address: &Address, value: &DslValue) -> Result<Vec<Vdi3805Mutation>, String> {
    let position = product_position(document, address.segments.get(2).ok_or("unknown product")?)?;
    let row = &document.catalog.products[position];
    let id = row.identity.article_number.clone();
    if address.template == "catalog.products[].configuration.attributes.kind" {
        let configuration = Configuration { attributes: attributes_from_records(row.sheet, &row.records), ..row.configuration.clone() };
        if configuration.attributes.to_value().get("kind") != Some(value) {
            return Err(format!("sheet {} describes attributes of another kind", row.sheet.0));
        }
        return Ok(vec![Vdi3805Mutation::ChangeProductConfiguration(ChangeProductConfiguration { id, new_configuration: configuration })]);
    }
    let product = edited(row, &address.segments[3..], value)?;
    Ok(if within(&address.template, "catalog.products[].title") {
        vec![Vdi3805Mutation::RenameProduct(RenameProduct { id, new_title: product.title })]
    } else if within(&address.template, "catalog.products[].configuration") {
        vec![Vdi3805Mutation::ChangeProductConfiguration(ChangeProductConfiguration { id, new_configuration: product.configuration })]
    } else {
        if held_elsewhere(document, position, &product.identity.article_number) {
            return Err(format!("another product has the article number '{}'", product.identity.article_number));
        }
        product_replacement(id, product, position)
    })
}

fn resolve_row_edit(document: &Vdi3805Snapshot, path: &str, value: &DslValue) -> Option<Result<Vec<Vdi3805Mutation>, String>> {
    let address = address(path).filter(|address| ROW_LEAVES.iter().any(|leaf| within(&address.template, leaf)))?;
    Some(if within(&address.template, "geometry") {
        geometry_edit(document, &address, value)
    } else if within(&address.template, "curves") {
        curve_edit(document, &address, value)
    } else if within(&address.template, "editionProfile") {
        row_key(&address).and_then(|sheet| edition_edit(sheet, value))
    } else {
        product_edit(document, &address, value)
    })
}

/// 🆔️ The first `prefix-number` that is not in `held`; `held` occupies at most as many numbers as it has ids.
fn fresh<'a>(prefix: &str, held: impl Iterator<Item = &'a str>) -> String {
    let held: std::collections::BTreeSet<&str> = held.collect();
    (1..=held.len() + 1).map(|number| format!("{prefix}-{number}")).find(|id| !held.contains(id.as_str())).expect("one number more than the held ids is free")
}

/// 🌱️ The row an insertion without a value adds to the list at `address`.
fn seeded_row(document: &Vdi3805Snapshot, address: &Address, rows: &[DslValue]) -> Result<DslValue, String> {
    let held = |field: &'static str| rows.iter().filter_map(move |row| match row.get(field) { Some(DslValue::String(value)) => Some(value.as_str()), _ => None });
    let holds = |field: &'static str, id: &str| held(field).any(|value| value == id);
    let linked = |field: &'static str| {
        let links: std::collections::BTreeSet<&str> = held(field).collect();
        let owner = &document.catalog.products[product_position(document, &address.segments[2])?].id;
        document.catalog.products.iter().map(|product| &product.id).find(|id| *id != owner && !links.contains(id.as_str())).cloned().ok_or_else(|| "the catalogue has no further product to link".to_string())
    };
    Ok(match address.template.as_str() {
        "catalog.products[].title" => LocalizedText { locale: if holds("locale", "en") { "de" } else { "en" }.into(), text: String::new() }.to_value(),
        "catalog.products[].configuration.functionRefs" => {
            let references: std::collections::BTreeSet<&str> = rows.iter().filter_map(|row| match row { DslValue::String(value) => Some(value.as_str()), _ => None }).collect();
            let curve = document.curves.keys().find(|id| !references.contains(id.as_str()));
            DslValue::String(curve.ok_or("the document has no further curve to reference")?.clone())
        }
        "catalog.products[].configuration.attributes.entries" => GenericAttribute { key: fresh("attribute", held("key")), value: String::new(), unit: None }.to_value(),
        "catalog.products[].accessories" => AccessoryLink { accessory_id: linked("accessoryId")?, required: false, quantity: 1 }.to_value(),
        "catalog.products[].components" => CompositionLink { component_id: linked("componentId")?, quantity: 1 }.to_value(),
        "geometry[].connections" => {
            let bbox = document.geometry.get(&row_key(address)?.to_owned()).ok_or("unknown geometry")?.bbox;
            ConnectionPoint { id: ["in", "out", "drain", "vent", "bypass"].into_iter().find(|id| !holds("id", id)).map_or_else(|| fresh("connection", held("id")), str::to_owned), medium: "water".into(), position: [bbox.min_x, bbox.min_y, bbox.min_z], direction: [1.0, 0.0, 0.0], diameter_mm: None }.to_value()
        }
        _ => {
            let last = document.curves.get(&row_key(address)?.to_owned()).ok_or("unknown curve")?.points.last();
            last.map_or(CurvePoint { x: 0.0, y: 0.0 }, |point| CurvePoint { x: point.x + 1.0, y: point.y }).to_value()
        }
    })
}

fn list_address(path: &str) -> Option<(Address, Option<PathSegment>)> {
    let mut address = address(path)?;
    let row = match address.segments.last() {
        Some(PathSegment::Field(_)) | None => None,
        Some(_) => address.segments.pop(),
    };
    if row.is_some() {
        address.template.truncate(address.template.len() - 2);
    }
    LISTS.contains(&address.template.as_str()).then_some((address, row))
}

fn resolve_list_edit(document: &Vdi3805Snapshot, edit: &NormEdit) -> Option<Result<Vec<Vdi3805Mutation>, String>> {
    let (NormEdit::InsertItem { path, index, .. } | NormEdit::RemoveItem { path, index }) = edit else { return None };
    let (address, row) = list_address(path).filter(|(_, row)| row.is_none() || matches!(edit, NormEdit::RemoveItem { .. }))?;
    Some((|| {
        let list = path_of(&address.segments);
        let mut rows = get_value_at_path(&document.to_value(), &list)?.as_array().ok_or_else(|| format!("{list} is not a list"))?.to_vec();
        if let NormEdit::InsertItem { value, .. } = edit {
            let seeded = match value {
                Some(value) => value.clone(),
                None => seeded_row(document, &address, &rows)?,
            };
            rows.insert((*index).min(rows.len()), seeded);
        } else {
            let position = resolve_list_index(&rows, &row.unwrap_or(PathSegment::Index(*index)), path)?;
            rows.remove(position);
        }
        resolve_row_edit(document, &list, &DslValue::Array(rows)).ok_or_else(|| format!("no kind sets '{list}'"))?
    })())
}

fn resolve_product_removal(document: &Vdi3805Snapshot, edit: &NormEdit) -> Option<Result<Vec<Vdi3805Mutation>, String>> {
    let NormEdit::RemoveItem { path, index } = edit else { return None };
    let address = address(path)?;
    let selector = match address.template.as_str() {
        "catalog.products" => PathSegment::Index(*index),
        "catalog.products[]" => address.segments[2].clone(),
        _ => return None,
    };
    Some(product_position(document, &selector).map(|position| vec![Vdi3805Mutation::RemoveProduct(RemoveProduct { id: document.catalog.products[position].identity.article_number.clone() })]))
}

/// 🌱️ A product added without a value, or with `{sheet}` alone, takes its new id as article number, because the kinds name products by article number; a named sheet decides the kind of its attributes.
fn resolve_product_insertion(document: &Vdi3805Snapshot, edit: &NormEdit) -> Option<Result<Vec<Vdi3805Mutation>, String>> {
    let NormEdit::InsertItem { path, index, value } = edit else { return None };
    let sheet = match value {
        None => None,
        Some(DslValue::Object(fields)) => match fields.as_slice() {
            [(key, sheet)] if key == "sheet" => Some(sheet),
            _ => return None,
        },
        Some(_) => return None,
    };
    (path == "catalog.products").then(|| {
        let mut product = CatalogueProduct::from_value(EDIT_RULES.seeded_row::<Vdi3805Snapshot, Vdi3805Mutation>(&document.to_value(), path)?).map_err(|error| error.to_string())?;
        product.id = fresh("products", document.catalog.products.iter().flat_map(|held| [held.id.as_str(), held.identity.article_number.as_str()]));
        product.identity.article_number = product.id.clone();
        if let Some(sheet) = sheet {
            let entry = SHEET_ENTRIES.iter().find(|entry| matches!(sheet, DslValue::Number(number) if number.as_f64() == f64::from(entry.id.0))).ok_or("VDI 3805 has no such sheet")?;
            product.sheet = entry.id;
            product.configuration.attributes = attributes_from_records(entry.id, &product.records);
        }
        Ok(vec![Vdi3805Mutation::AddProduct(AddProduct { product, index: Some(*index) })])
    })
}

/// 🧾️ Adds or removes a native record; record 100 opens the product, and only the last record has a kind of its own, so every other place replaces the product and its record count.
fn resolve_record_list_edit(document: &Vdi3805Snapshot, edit: &NormEdit) -> Option<Result<Vec<Vdi3805Mutation>, String>> {
    let (NormEdit::InsertItem { path, index, .. } | NormEdit::RemoveItem { path, index }) = edit else { return None };
    let address = address(path)?;
    let row = match (address.template.as_str(), edit) {
        ("catalog.products[].records", _) => PathSegment::Index(*index),
        ("catalog.products[].records[]", NormEdit::RemoveItem { .. }) => address.segments[4].clone(),
        _ => return None,
    };
    Some((|| {
        let position = product_position(document, &address.segments[2])?;
        let mut product = document.catalog.products[position].clone();
        let (id, last) = (product.identity.article_number.clone(), product.records.len());
        let addressable = product.id == id;
        let count = document.catalog.file.record_count;
        let record_count = if let NormEdit::InsertItem { value, .. } = edit {
            let record = NativeRecord::from_value(value.clone().ok_or("a new source record needs its family and fields")?).map_err(|error| error.to_string())?;
            let at = if record.family.0 == "100" { 0 } else { (*index).min(last) };
            if at == last && addressable && record.extensions == Default::default() && record.fields.first() == Some(&record.family.0) {
                return Ok(vec![Vdi3805Mutation::ChangeProductRecords(ChangeProductRecords { id, record_index: last, new_fields: record.fields })]);
            }
            product.records.insert(at, record);
            count.checked_add(1)
        } else {
            let PathSegment::Index(at) = row else { return Err("a source record is addressed by its position".into()) };
            let record = product.records.get(at).ok_or("Source record does not exist")?;
            if at + 1 == last && addressable && count > 0 && record.extensions == Default::default() {
                return Ok(vec![Vdi3805Mutation::ChangeProductRecords(ChangeProductRecords { id, record_index: at, new_fields: Vec::new() })]);
            }
            product.records.remove(at);
            Some(count.saturating_sub(1))
        }
        .ok_or("Source record count overflow")?;
        let mut steps = product_replacement(id, product, position);
        if record_count != count {
            let new_manufacturer_file = ManufacturerFile { record_count, ..document.catalog.file.clone() };
            steps.push(Vdi3805Mutation::ChangeManufacturerFile(ChangeManufacturerFile { new_manufacturer_file }));
        }
        Ok(steps)
    })())
}

/// 🧾️ The product selector, the record and the field of a native record field path.
fn record_field(path: &str) -> Option<(PathSegment, usize, usize)> {
    let address = address(path).filter(|address| address.template == "catalog.products[].records[].fields[]")?;
    match (&address.segments[4], &address.segments[6]) {
        (PathSegment::Index(record), PathSegment::Index(field)) => Some((address.segments[2].clone(), *record, *field)),
        _ => None,
    }
}

fn resolve_record_edit(document: &Vdi3805Snapshot, path: &str, value: &DslValue) -> Option<Result<Vec<Vdi3805Mutation>, String>> {
    let (selector, record_index, field_index) = record_field(path)?;
    Some((|| {
        let DslValue::String(value) = value else { return Err("Source field must be text".into()); };
        if value.contains([';', '\n', '\r']) { return Err("Source field contains a record delimiter".into()); }
        let position = product_position(document, &selector)?;
        let product = &document.catalog.products[position];
        let id = product.identity.article_number.clone();
        if product.id != id || document.catalog.products.iter().filter(|other| other.id == id).count() != 1 {
            return Err("Source product identity is ambiguous".into());
        }
        if let Some(record) = product.records.get(record_index).filter(|record| field_index == 0 && !record.fields.is_empty() && record.family.0 == *value && record.fields[0] != *value) {
            let mut product = product.clone();
            product.records[record_index].fields = std::iter::once(value.clone()).chain(record.fields.iter().skip(1).cloned()).collect();
            return Ok(product_replacement(id, product, position));
        }
        let mut fields = match product.records.get(record_index) {
            Some(record) => record.fields.clone(),
            None if record_index == product.records.len() && field_index == 0 => Vec::new(),
            None => return Err("Source record does not exist".into()),
        };
        if field_index > fields.len() { return Err("Source fields must be appended sequentially".into()); }
        if field_index == fields.len() { fields.push(value.clone()); } else { fields[field_index] = value.clone(); }
        Ok(vec![Vdi3805Mutation::ChangeProductRecords(ChangeProductRecords { id, record_index, new_fields: fields })])
    })())
}

/// 🧩️ Every owner of extension fields.
const EXTENSION_OWNERS: [&str; 4] = ["catalog", "catalog.file", "catalog.products[]", "catalog.products[].records[]"];

/// 🧩️ What an extension path names: the whole bag, its map of fields, or one field by its name as written.
enum ExtensionLeaf {
    Bag,
    Fields,
    Field(String),
}

/// 🧩️ The owner and the leaf of an extension path. The name of a field is the rest of the path or its `[id=…]` selector, taken as written, so a manufacturer's own name may hold any character.
fn extension_path(path: &str) -> Option<(Address, ExtensionLeaf)> {
    let (owner, tail) = path.split_once(".extensions")?;
    let leaf = match tail {
        "" => ExtensionLeaf::Bag,
        ".fields" => ExtensionLeaf::Fields,
        _ => ExtensionLeaf::Field(tail.strip_prefix(".fields.").or_else(|| tail.strip_prefix(".fields[id=")?.strip_suffix(']'))?.to_owned()),
    };
    address(owner).filter(|address| EXTENSION_OWNERS.contains(&address.template.as_str())).map(|address| (address, leaf))
}

/// 🧩️ `bag` after the edit: text at the map of fields adds an empty field of that name, text at a field writes its value, null removes it.
fn edited_extensions(bag: &ExtensionBag, leaf: &ExtensionLeaf, value: &DslValue) -> Result<ExtensionBag, String> {
    let mut next = bag.clone();
    match (leaf, value) {
        (ExtensionLeaf::Fields, DslValue::String(name)) => {
            if name.trim().is_empty() {
                return Err("An extension field needs a name. / Ein Erweiterungsfeld braucht einen Namen.".into());
            }
            if next.fields.contains_key(name) {
                return Err(format!("The extension field `{name}` already exists. / Das Erweiterungsfeld `{name}` gibt es bereits."));
            }
            next.fields.cold_insert(name.clone(), String::new());
        }
        (ExtensionLeaf::Field(name), DslValue::Null) => {
            next.fields.cold_remove(name).ok_or_else(|| format!("The extension field `{name}` does not exist. / Das Erweiterungsfeld `{name}` gibt es nicht."))?;
        }
        (ExtensionLeaf::Field(name), DslValue::String(text)) => {
            next.fields.cold_insert(name.clone(), text.clone());
        }
        (ExtensionLeaf::Field(name), _) => return Err(format!("The extension field `{name}` holds text. / Das Erweiterungsfeld `{name}` enthält Text.")),
        (ExtensionLeaf::Bag, _) => next = ExtensionBag::from_value(value.clone()).map_err(|error| error.to_string())?,
        (ExtensionLeaf::Fields, _) => next.fields = FromValue::from_value(value.clone()).map_err(|error| error.to_string())?,
    }
    Ok(next)
}

/// 🧩️ Edits the extension fields of the catalogue, its file header, a product or a native record; a product without an unambiguous address of its own records is replaced as a whole.
fn resolve_extension_edit(document: &Vdi3805Snapshot, path: &str, value: &DslValue) -> Option<Result<Vec<Vdi3805Mutation>, String>> {
    let (address, leaf) = extension_path(path)?;
    let catalog = &document.catalog;
    Some((|| {
        if address.template == "catalog" {
            return Ok(vec![Vdi3805Mutation::ChangeCatalogExtensions(ChangeCatalogExtensions { new_extensions: edited_extensions(&catalog.extensions, &leaf, value)? })]);
        }
        if address.template == "catalog.file" {
            let new_manufacturer_file = ManufacturerFile { extensions: edited_extensions(&catalog.file.extensions, &leaf, value)?, ..catalog.file.clone() };
            return Ok(vec![Vdi3805Mutation::ChangeManufacturerFile(ChangeManufacturerFile { new_manufacturer_file })]);
        }
        let position = product_position(document, &address.segments[2])?;
        let mut product = catalog.products[position].clone();
        let id = product.identity.article_number.clone();
        match address.segments.get(4) {
            None => product.extensions = edited_extensions(&product.extensions, &leaf, value)?,
            Some(PathSegment::Index(record_index)) => {
                let record = product.records.get_mut(*record_index).ok_or("Source record does not exist")?;
                let new_extensions = edited_extensions(&record.extensions, &leaf, value)?;
                if product.id == id && catalog.products.iter().filter(|other| other.id == id).count() == 1 {
                    return Ok(vec![Vdi3805Mutation::ChangeRecordExtensions(ChangeRecordExtensions { id, record_index: *record_index, new_extensions })]);
                }
                record.extensions = new_extensions;
            }
            Some(_) => return Err("a source record is addressed by its position".into()),
        }
        Ok(product_replacement(id, product, position))
    })())
}

/// 🗣️ A refusal in both languages.
fn refusal(copy: LocalizedCopy) -> String {
    format!("{} / {}", copy.en, copy.de)
}

/// 0️⃣ States that the 0 of an entry is meant, or withdraws the statement: `<entry>.statedZero` set to the reason, to blank text or to null.
fn resolve_statement_edit(document: &Vdi3805Snapshot, path: &str, value: &DslValue) -> Option<Result<Vec<Vdi3805Mutation>, String>> {
    path.strip_suffix(STATED_ZERO_FIELD)?;
    let edit = statement_edit(path, value, document.stated(), ZERO_PATHS, &document.zero_entries())?;
    Some(edit.map_err(refusal).map(|edit| {
        vec![match edit {
            StatementEdit::State(statement) => Vdi3805Mutation::ChangeStatedZero(ChangeStatedZero { path: statement.path, new_reason: statement.reason }),
            StatementEdit::Withdraw(path) => Vdi3805Mutation::RemoveStatedZero(RemoveStatedZero { path }),
        }]
    }))
}

/// ➖️ Withdraws a statement by its place in `statedZeros`, also one on an entry that cannot be stated.
fn resolve_statement_removal(document: &Vdi3805Snapshot, edit: &NormEdit) -> Option<Result<Vec<Vdi3805Mutation>, String>> {
    let NormEdit::RemoveItem { path, index } = edit else { return None };
    (path == "statedZeros").then(|| {
        let statement = document.stated().get(*index).ok_or("unknown stated zero")?;
        Ok(vec![Vdi3805Mutation::RemoveStatedZero(RemoveStatedZero { path: statement.path.clone() })])
    })
}

/// ↪️ The value path of the row an edit renames, before and after.
fn renamed_row(edit: &NormEdit) -> Option<(String, String)> {
    let NormEdit::SetField { path, value } = edit else { return None };
    let (row, map) = (path.strip_suffix(".id")?, path.starts_with("curves"));
    let list = if map { "curves" } else { row.starts_with("catalog.products[id=").then_some("catalog.products")? };
    let address = address(row).filter(|address| address.template == format!("{list}[]"))?;
    Some((path_of(&address.segments), format!("{list}[id={}]", value.as_str()?)))
}

/// 🔗️ States again what the steps of one edit dropped although the entry ends with the same value, such as a curve that is replaced to change its unit.
fn keeping_statements(document: &Vdi3805Snapshot, edit: &NormEdit, mut steps: Vec<Vdi3805Mutation>) -> Result<Vec<Vdi3805Mutation>, String> {
    if document.stated().is_empty() || steps.len() < 2 {
        return Ok(steps);
    }
    let after = steps.iter().try_fold(document.clone(), |document, step| crate::apply_vdi3805_mutation(&document, step).map(|(next, _)| next))?;
    let renamed = renamed_row(edit);
    let renamed = renamed.as_ref().map(|(old, new)| (old.as_str(), new.as_str()));
    let kept = restated(document.stated(), after.stated(), &document.zero_entries(), &after.zero_entries(), renamed);
    steps.extend(kept.into_iter().map(|statement| Vdi3805Mutation::ChangeStatedZero(ChangeStatedZero { path: statement.path, new_reason: statement.reason })));
    Ok(steps)
}

/// 🖊️ Whether `path` has an editor setter: a leaf of [`EDIT_RULES`], of [`ROW_LEAVES`], a native record field, an extension field or the statement of an entry that can be 0.
pub fn can_set_field(path: &str) -> bool {
    stated_entry(ZERO_PATHS, path).is_some() || EDIT_RULES.can_set_field(path) || extension_path(path).is_some() || record_field(path).is_some() || address(path).is_some_and(|address| ROW_LEAVES.iter().any(|leaf| within(&address.template, leaf)))
}

/// ➕️ Whether the list at `path` gains rows in the editor.
pub fn can_insert_item(path: &str) -> bool {
    EDIT_RULES.can_insert_item(path) || list_address(path).is_some_and(|(_, row)| row.is_none())
}

/// ➖️ Whether the list or row at `path` loses rows in the editor.
pub fn can_remove_item(path: &str) -> bool {
    path == "statedZeros" || EDIT_RULES.can_remove_item(path, ID_REMOVALS.iter().map(|rule| rule.path)) || list_address(path).is_some() || address(path).is_some_and(|address| matches!(address.template.as_str(), "catalog.products[].records" | "catalog.products[].records[]"))
}

/// 🎯️ Resolves an editor edit into concrete kind mutations, folded as one undo step: stated zeros, extension fields and record fields, then map rows and product parts, then nested lists, native records and product removals, then every other path through [`EDIT_RULES`].
pub fn resolve_edit(document: &Vdi3805Snapshot, edit: &NormEdit) -> Result<Vec<Vdi3805Mutation>, String> {
    let own = match edit {
        NormEdit::SetField { path, value } => resolve_extension_edit(document, path, value).or_else(|| resolve_statement_edit(document, path, value)).or_else(|| resolve_record_edit(document, path, value)).or_else(|| resolve_row_edit(document, path, value)),
        _ => resolve_statement_removal(document, edit).or_else(|| resolve_list_edit(document, edit)).or_else(|| resolve_record_list_edit(document, edit)).or_else(|| resolve_product_removal(document, edit)).or_else(|| resolve_product_insertion(document, edit)),
    };
    own.unwrap_or_else(|| EDIT_RULES.resolve_with_id_removals(ID_REMOVALS, document, edit)).and_then(|steps| keeping_statements(document, edit, steps))
}
