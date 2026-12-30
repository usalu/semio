//! 🧰️ VDI 3805 compliance helpers: part labels, localized copy, subject paths, edition profile lookup, per-sheet attribute extraction and the remedies shared by the sheet checks.

use super::*;
use semio_s_artifact_norm_vdi3805_checks::names::{attribute_field_name, attribute_name};

//#region 🔖️ComplianceReport
pub fn part_label(sheet: u16) -> String {
    match sheet {
        1 => "VDI 3805 Blatt 1".into(),
        n => format!("VDI 3805 Blatt {n}"),
    }
}

/// 💬️ A text in both languages; a quotation of an empty entry says that it is empty.
pub fn copy(en: impl Into<String>, de: impl Into<String>) -> LocalizedCopy {
    let told = |text: String, empty: &str| if text.contains("``") { text.replace("``", empty) } else { text };
    LocalizedCopy::new(told(en.into(), "(empty)"), told(de.into(), "(leer)"))
}

pub fn product_path(article: &str, field: &str) -> String {
    format!("catalog.products[id={article}].{field}")
}

/// 🧭️ Moves every path of `checks` under the product row `id` to `row`, the path [`ManufacturerCatalog::product_paths`] gives that row; the checks themselves name a product by its id. A row named by its position marks its check ids with `@<row>`, so rows with one id keep separate checks.
pub fn addressed(mut checks: Vec<CheckResult>, id: &str, row: &str) -> Vec<CheckResult> {
    let position = row.strip_prefix("catalog.products[").and_then(|rest| rest.strip_suffix(']')).and_then(|rest| rest.parse::<usize>().ok());
    for check in &mut checks {
        if let Some(position) = position {
            check.id.push_str(&format!("@{}", position + 1));
        }
        address_subject(&mut check.subject, id, row);
        check.remedies.iter_mut().for_each(|remedy| address_remedy(remedy, id, row));
    }
    checks
}

/// 🧭️ [`addressed`] for one remedy and its joint targets; a remedy on a geometry or curve whose key no value path can write stays a hint on the whole map.
pub fn address_remedy(remedy: &mut Remedy, id: &str, row: &str) {
    remedy.applicable &= address_subject(&mut remedy.target, id, row);
    remedy.options.iter_mut().for_each(|option| move_path(option, id, row));
}

fn address_subject(subject: &mut SubjectRef, id: &str, row: &str) -> bool {
    move_path(&mut subject.path, id, row);
    let map = ["geometry", "curves"].into_iter().find(|map| subject.path.strip_prefix(map).is_some_and(|rest| rest.starts_with("[id=")));
    match map.filter(|_| !addressable_id(&subject.entity_id)) {
        Some(map) => subject.path = map.to_owned(),
        None => return true,
    }
    false
}

fn move_path(path: &mut String, id: &str, row: &str) {
    let Some(leaf) = path.strip_prefix("catalog.products[id=").and_then(|rest| rest.strip_prefix(id)).and_then(|rest| rest.strip_prefix(']')) else { return };
    let moved = format!("{row}{leaf}");
    *path = moved;
}

pub fn curve_point_path(curve_id: &str, index: usize, axis: &str) -> String {
    format!("curves[id={curve_id}].points[{index}].{axis}")
}

pub fn nearest_dn(dn: u16) -> u16 {
    VALVE_DN_SERIES.iter().copied().min_by_key(|c| (*c as i32 - dn as i32).unsigned_abs()).unwrap_or(50)
}

pub fn is_operative(status: SchemaStatus) -> bool {
    matches!(status, SchemaStatus::Published | SchemaStatus::Checked)
}

/// 📋 Mandatory Blatt attribute keys carried in native 210 (or typed attributes) per sheet + edition profile.
pub fn sheet_mandatory_keys(sheet: u16, profile: EditionProfileChoice) -> &'static [&'static str] {
    let current = match sheet {
        2 => &["dn", "kvs", "pressure_class", "connection_type", "authority_min", "authority_max"][..],
        6 => &["standard_output_w", "n", "length_m", "height_m", "depth_m", "connection_type"][..],
        4 => &["dn_suction", "dn_discharge", "nominal_flow_m3_s", "nominal_head_m", "motor_power_w", "hydraulic_efficiency"][..],
        3 => &["nominal_heat_output_w", "fuel_type", "flow_temp_max_c", "return_temp_min_c"][..],
        14 => &["product_group", "type_code", "dn", "pressure_class"][..],
        11 | 44 | 45 | 50 | 51 | 52 | 54 | 55 | 99 => {
            &["product_group", "type_code", "dn"][..]
        }
        5 | 7 | 8 | 9 | 10 | 16 | 17 | 18..=24 | 26 | 27 | 28 | 29 | 32..=38 | 40..=43 | 53 | 60..=66 | 100 => &[],
        _ => &["product_group", "type_code"][..],
    };
    let legacy = match sheet {
        14 => &["product_group", "dn"][..],
        _ => current,
    };
    match profile {
        EditionProfileChoice::Legacy => legacy,
        EditionProfileChoice::Current => current,
    }
}

/// 📏 Blatt-sourced numeric domains (VDI 3805 Part 1 §5 field ranges + product-sheet tables).
/// 📘 DN series and numerical ranges used by the catalogue checks.
pub fn sheet_numeric_bounds(sheet: u16) -> &'static [(&'static str, f64, f64)] {
    const BOUNDS_DN: &[(&str, f64, f64)] = &[("dn", SHEET_NUMERIC_BOUNDS_DN.0, SHEET_NUMERIC_BOUNDS_DN.1)];
    match sheet {
        14 => BOUNDS_DN,
        11 | 44 | 45 | 50 | 51 | 52 | 54 | 55 | 99 => BOUNDS_DN,
        _ => &[],
    }
}

/// 🔌️ VDI 3805-1 §5.2 — common connection port ids on product geometry.
pub const CONNECTION_ID_CODES: &[&str] = &["in", "out", "drain", "vent", "bypass"];

/// 💧 VDI 3805-1 §5.2 — connection medium codes.
pub const CONNECTION_MEDIUM_CODES: &[&str] = &["water", "air", "glycol", "steam", "refrigerant"];

pub fn code_list_for_key(key: &str) -> Option<&'static [&'static str]> {
    match key {
        "connection_type" => Some(CONNECTION_TYPE_CODES),
        "pressure_class" => Some(PRESSURE_CLASS_CODES),
        "type_code" => Some(TYPE_CODE_CODES),
        "fuel_type" => Some(&["gas", "oil", "electric", "biomass", "district"]),
        _ => None,
    }
}

pub fn record_kv(records: &[NativeRecord]) -> BTreeMap<String, String> {
    let mut kv = BTreeMap::new();
    for record in records {
        if record.family.0.as_str() == "210" {
            let mut it = record.fields.iter().skip(1);
            while let (Some(k), Some(v)) = (it.next(), it.next()) {
                if k.parse::<f64>().is_err() {
                    kv.insert(k.to_lowercase(), v.clone());
                }
            }
        } else if record.family.0.as_str() == "110" && record.fields.len() > 4 {
            let mut it = record.fields.iter().skip(4);
            while let (Some(k), Some(v)) = (it.next(), it.next()) {
                if k.parse::<f64>().is_err() {
                    kv.insert(k.to_lowercase(), v.clone());
                }
            }
        }
        if record.family.0 == RecordFamilyId::R100 {
            if let Some(group) = record.fields.get(2) {
                kv.entry("product_group".into()).or_insert_with(|| group.clone());
            }
        }
    }
    kv
}

pub fn profile_for_sheet(document: &Vdi3805Snapshot, sheet: u16) -> EditionProfileChoice {
    document
        .edition_profile
        .get(&sheet.to_string())
        .copied()
        .unwrap_or(EditionProfileChoice::Current)
}

pub fn valve_attrs_from_product(product: &CatalogueProduct) -> ValveHeatingAttributes {
    match &product.configuration.attributes {
        SheetAttributes::ValveHeating(a) => a.clone(),
        _ => match attributes_from_records(product.sheet, &product.records) {
            SheetAttributes::ValveHeating(a) => a,
            _ => ValveHeatingAttributes::from_kvs_m3_h(0, 0.0, "", "", 0.0, 0.0),
        },
    }
}

pub fn radiator_attrs_from_product(product: &CatalogueProduct) -> RadiatorAttributes {
    match &product.configuration.attributes {
        SheetAttributes::Radiator(a) => a.clone(),
        _ => match attributes_from_records(product.sheet, &product.records) {
            SheetAttributes::Radiator(a) => a,
            _ => RadiatorAttributes {
                standard_output_w: 0.0,
                heat_exponent_n: 0.0,
                length_m: 0.0,
                height_m: 0.0,
                depth_m: 0.0,
                connection_type: String::new(),
            },
        },
    }
}

pub fn pump_attrs_from_product(product: &CatalogueProduct) -> PumpHeatingAttributes {
    match &product.configuration.attributes {
        SheetAttributes::PumpHeating(a) => a.clone(),
        _ => match attributes_from_records(product.sheet, &product.records) {
            SheetAttributes::PumpHeating(a) => a,
            _ => PumpHeatingAttributes {
                dn_suction: 0,
                dn_discharge: 0,
                nominal_flow_m3_s: 0.0,
                nominal_head_m: 0.0,
                motor_power_w: 0.0,
                hydraulic_efficiency: 0.0,
                qh_curve_ref: None,
            },
        },
    }
}

pub fn heat_attrs_from_product(product: &CatalogueProduct) -> HeatGeneratorAttributes {
    match &product.configuration.attributes {
        SheetAttributes::HeatGenerator(a) => a.clone(),
        _ => match attributes_from_records(product.sheet, &product.records) {
            SheetAttributes::HeatGenerator(a) => a,
            _ => HeatGeneratorAttributes {
                nominal_heat_output_w: 0.0,
                fuel_type: String::new(),
                flow_temp_max_c: 0.0,
                return_temp_min_c: 0.0,
            },
        },
    }
}

pub fn attr_leaf_path(article: &str, leaf: &str) -> String {
    product_path(article, &format!("configuration.attributes.{leaf}"))
}

//#region 🩹️Remedies
/// 📋️ Names in running text: `` `a`, `b` ``; a name that quotes a stored key itself, as [`attribute_name`] does, stands as it is.
pub fn listed<T: std::fmt::Display>(names: impl IntoIterator<Item = T>) -> String {
    names.into_iter().map(|name| name.to_string()).map(|name| if name.contains('`') { name } else { format!("`{name}`") }).collect::<Vec<_>>().join(", ")
}

/// 🔑️ Attributes in running text, each by its name and its key in record 210.
pub fn listed_attributes(keys: &[&str]) -> LocalizedCopy {
    let names: Vec<LocalizedCopy> = keys.iter().map(|key| attribute_name(key)).collect();
    let joined = |pick: fn(&LocalizedCopy) -> &str| names.iter().map(pick).collect::<Vec<_>>().join(", ");
    copy(joined(|name| &name.en), joined(|name| &name.de))
}

/// 🔖️ The name of an edition profile inside a sentence.
pub fn profile_name(profile: EditionProfileChoice) -> LocalizedCopy {
    match profile {
        EditionProfileChoice::Legacy => copy("previous edition", "vorherige Ausgabe"),
        EditionProfileChoice::Current => copy("current edition", "aktuelle Ausgabe"),
    }
}

/// 🎛️ The most targets one remedy offers; a longer list says that it goes on.
pub const MOST_CHOICES: usize = 50;

fn offered(mut options: Vec<String>, action: LocalizedCopy) -> (Vec<String>, LocalizedCopy) {
    if options.len() <= MOST_CHOICES {
        return (options, action);
    }
    options.truncate(MOST_CHOICES);
    (options, copy(format!("{} Only the first {MOST_CHOICES} are offered.", action.en), format!("{} Nur die ersten {MOST_CHOICES} werden angeboten.", action.de)))
}

/// 🎛️ Offers `options` at `target`, at most [`MOST_CHOICES`]; without an option it only names what to change.
pub fn choice(target: SubjectRef, options: Vec<String>, action: LocalizedCopy) -> Remedy {
    if options.is_empty() {
        return Remedy::advisory(target, action);
    }
    let (options, action) = offered(options, action);
    Remedy::one_of(target, options, action)
}

pub fn codes(options: &[&str]) -> Vec<String> {
    options.iter().map(|option| (*option).to_owned()).collect()
}

/// 🔢️ One numeric write of a remedy that may change several fields together.
pub struct Write {
    pub target: SubjectRef,
    pub kind: QuantityKind,
    pub current: f64,
    pub required: f64,
}

/// 🧩️ The writes as one plan that is applied together, or a notice when a value is not finite, nothing changes or the plan is too long.
pub fn joint(target: SubjectRef, writes: Vec<Write>, action: LocalizedCopy) -> Vec<Remedy> {
    if writes.is_empty() || writes.len() > semio_s_plugin_norm_compliance::MAX_REMEDY_WRITES || writes.iter().any(|write| !write.required.is_finite()) {
        return vec![Remedy::advisory(target, action)];
    }
    let plan: Vec<String> = if writes.len() == 1 { Vec::new() } else { writes.iter().map(|write| write.target.path.clone()).collect() };
    writes
        .into_iter()
        .map(|write| {
            let mut remedy = Remedy::exactly(write.target, Quantity::new(write.kind, write.current), Quantity::new(write.kind, write.required), action.clone());
            remedy.options.clone_from(&plan);
            remedy
        })
        .collect()
}

/// 📦️ The products a link of `article` can point at, one more than a remedy offers.
pub fn other_products(product_ids: &BTreeSet<String>, article: &str) -> Vec<String> {
    product_ids.iter().filter(|id| id.as_str() != article && !id.trim().is_empty()).take(MOST_CHOICES + 1).cloned().collect()
}

/// 🏭️ The one manufacturer code all products share, when there is one.
pub fn shared_manufacturer(document: &Vdi3805Snapshot) -> Vec<String> {
    let codes: BTreeSet<&String> = document.catalog.products.iter().map(|product| &product.identity.manufacturer_code).filter(|code| !code.is_empty()).collect();
    if codes.len() == 1 { codes.into_iter().cloned().collect() } else { Vec::new() }
}

/// 🧾️ Offers `options` for a native record field, when the field can be written.
pub fn record_field_choice(product: &CatalogueProduct, record: usize, field: usize, options: Vec<String>, name: LocalizedCopy, action: LocalizedCopy) -> Remedy {
    let held = product.records.get(record).is_some_and(|held| field < held.fields.len());
    let writable = if held && product.id == product.identity.article_number { options.into_iter().filter(|value| !value.is_empty() && !value.contains([';', '\n', '\r'])).collect() } else { Vec::new() };
    let path = if held { format!("records[{record}].fields[{field}]") } else { format!("records[{record}]") };
    choice(SubjectRef::new(&product.id, product_path(&product.id, &path), name), writable, action)
}

/// 🧾️ Writes `value` into a native record field, when the field can be written.
pub fn record_field_remedy(product: &CatalogueProduct, record: usize, field: usize, value: &str, name: LocalizedCopy, action: LocalizedCopy) -> Remedy {
    record_field_choice(product, record, field, vec![value.to_owned()], name, action)
}

/// 🧾️ What the document itself offers for an empty record field: the identity for record 100, the admitted values of the key before it for record 210.
pub fn empty_field_options(product: &CatalogueProduct, record: &NativeRecord, field: usize) -> Vec<String> {
    let identity = &product.identity;
    match (record.family.0.as_str(), field) {
        (RecordFamilyId::R100, 1) => vec![identity.manufacturer_code.clone()],
        (RecordFamilyId::R100, 2) => vec![identity.product_group.clone()],
        (RecordFamilyId::R100, 3) => vec![product.id.clone()],
        (RecordFamilyId::R100, 4) => vec![product.sheet.0.to_string()],
        (RecordFamilyId::R210, _) if field % 2 == 0 => attribute_options(&record.fields[field - 1].to_lowercase()),
        _ => Vec::new(),
    }
}

/// ➕️ Applies every remedy of a list to one check.
pub fn remedied(check: CheckBuilder, remedies: impl IntoIterator<Item = Remedy>) -> CheckBuilder {
    remedies.into_iter().fold(check, CheckBuilder::remedy)
}

/// 🔢️ Field numbers in running text: `4, 5`.
pub fn places<T: std::fmt::Display>(places: impl IntoIterator<Item = T>) -> String {
    places.into_iter().map(|place| place.to_string()).collect::<Vec<_>>().join(", ")
}

/// 🔗️ Points a link at an existing row, or removes the link when none is left.
pub fn relink(entity: &str, row: String, leaf: &str, options: Vec<String>, name: LocalizedCopy) -> Remedy {
    if options.is_empty() {
        return Remedy::remove(SubjectRef::new(entity, row, name), copy("Remove the link, because the document holds no other target.", "Verweis entfernen, da das Dokument kein anderes Ziel enthält."));
    }
    choice(SubjectRef::new(entity, format!("{row}{leaf}"), name), options, copy("Choose an existing target.", "Vorhandenes Ziel wählen."))
}

fn json_text(value: &str) -> String {
    value.chars().fold(String::from("\""), |text, letter| match letter {
        '"' | '\\' => format!("{text}\\{letter}"),
        letter if letter.is_control() => format!("{text}\\u{:04x}", letter as u32),
        letter => text + &letter.to_string(),
    }) + "\""
}

/// 🌍️ A localized text as the row of an insertion.
pub fn localized_row(locale: &str, text: &str) -> String {
    format!("{{\"locale\":{},\"text\":{}}}", json_text(locale), json_text(text))
}

fn records_subject(product: &CatalogueProduct) -> SubjectRef {
    SubjectRef::new(&product.id, product_path(&product.id, "records"), copy("Native records", "Native Datensätze"))
}

/// 🧾️ Adds a native record whose first field is its family.
pub fn record_insertion(product: &CatalogueProduct, fields: &[String], action: LocalizedCopy) -> Remedy {
    let texts: Vec<String> = fields.iter().map(|field| json_text(field)).collect();
    let row = format!("{{\"family\":{},\"fields\":[{}],\"extensions\":{{\"fields\":{{}}}}}}", texts[0], texts.join(","));
    Remedy::insert(records_subject(product), row, Quantity::new(QuantityKind::Dimensionless, 1.0), action)
}

/// 🪪️ Adds the identity record 100 from the product identity.
pub fn identity_record_remedy(product: &CatalogueProduct) -> Remedy {
    let identity = &product.identity;
    let fields = ["100", &identity.manufacturer_code, &identity.product_group, &identity.article_number, &product.sheet.0.to_string()].map(str::to_owned);
    if fields.iter().any(String::is_empty) {
        return Remedy::advisory(records_subject(product), copy("Complete the product identity, then add record 100.", "Produktidentität vervollständigen und danach Satz 100 ergänzen."));
    }
    record_insertion(product, &fields, copy("Add record 100 from the product identity.", "Satz 100 aus der Produktidentität ergänzen."))
}

/// 🪪️ The repairs of an identity that departs from record 100: the record decides, except for an article number the product id confirms.
pub fn identity_remedies(product: &CatalogueProduct) -> Vec<Remedy> {
    let Some((index, record)) = product.records.iter().enumerate().find(|(_, record)| record.family.0 == RecordFamilyId::R100) else {
        return vec![identity_record_remedy(product)];
    };
    let held = |field: usize| record.fields.get(field).map_or("", String::as_str);
    let identity = &product.identity;
    let leaf = |field: &str, name: LocalizedCopy, value: &str| {
        let action = copy(format!("Set {} to `{value}`.", name.en), format!("{} auf `{value}` setzen.", name.de));
        Remedy::one_of(SubjectRef::new(&product.id, product_path(&product.id, field), name), vec![value.to_owned()], action)
    };
    if product.id.is_empty() {
        return vec![Remedy::advisory(SubjectRef::new("", product_path("", "id"), copy("Product id", "Produkt-ID")), copy("Enter the product id.", "Produkt-ID eintragen."))];
    }
    let mut out = Vec::new();
    for (field, path, name, value) in [
        (1, "identity.manufacturerCode", copy("Manufacturer code", "Herstellercode"), &identity.manufacturer_code),
        (2, "identity.productGroup", copy("Product group", "Produktgruppe"), &identity.product_group),
    ] {
        if !held(field).is_empty() && held(field) != value {
            out.push(leaf(path, name, held(field)));
        } else if held(field).is_empty() {
            let action = copy(format!("Enter the {} in record 100.", name.en.to_lowercase()), format!("{} in Satz 100 eintragen.", name.de));
            out.push(record_field_remedy(product, index, field, value, name, action));
        }
    }
    let sheet = product.sheet.0.to_string();
    if held(4).trim() != sheet {
        if let Some(named) = held(4).trim().parse::<u16>().ok().filter(|named| SHEET_ENTRIES.iter().any(|entry| entry.id.0 == *named)) {
            out.push(leaf("sheet", copy("Product sheet", "Produktblatt"), &named.to_string()));
        }
        out.push(record_field_remedy(product, index, 4, &sheet, copy("Sheet in record 100", "Blatt in Satz 100"), copy(format!("Enter sheet {sheet} in record 100."), format!("Blatt {sheet} in Satz 100 eintragen."))));
    }
    for other in second_identities(product) {
        let row = SubjectRef::new(&product.id, product_path(&product.id, &format!("records[{other}]")), copy(format!("Record {}", other + 1), format!("Satz {}", other + 1)));
        out.push(Remedy::remove(row, copy("Remove the record 100 that names another product.", "Satz 100 entfernen, der ein anderes Produkt nennt.")));
    }
    let (id, article, number) = (product.id.as_str(), identity.article_number.as_str(), held(3));
    if id != article {
        out.push(leaf("identity.articleNumber", copy("Article number", "Artikelnummer"), id));
    }
    if number != id {
        out.push(record_field_remedy(product, index, 3, id, copy("Article number in record 100", "Artikelnummer in Satz 100"), copy("Enter the product id as the article number in record 100.", "Produkt-ID als Artikelnummer in Satz 100 eintragen.")));
    }
    out
}

/// 🪪️ The positions of further records 100 that contradict the first one in a filled field.
pub fn second_identities(product: &CatalogueProduct) -> Vec<usize> {
    let mut records = product.records.iter().enumerate().filter(|(_, record)| record.family.0 == RecordFamilyId::R100);
    let Some((_, first)) = records.next() else { return Vec::new() };
    let departs = |record: &NativeRecord| (1..5).any(|field| matches!((first.fields.get(field), record.fields.get(field)), (Some(one), Some(other)) if !one.trim().is_empty() && !other.trim().is_empty() && one.trim() != other.trim()));
    records.filter(|(_, record)| departs(record)).map(|(index, _)| index).collect()
}

/// 🪪️ A non-empty field of the identity record 100.
pub fn identity_field(product: &CatalogueProduct, field: usize) -> Vec<String> {
    product.records.iter().find(|record| record.family.0 == RecordFamilyId::R100).and_then(|record| record.fields.get(field)).filter(|held| !held.trim().is_empty()).cloned().into_iter().collect()
}

/// 🔎️ Where the value of a keyed attribute is stored: the generic entry, unless record 210 departs from it or holds the value alone.
pub fn attribute_value_path(product: &CatalogueProduct, key: &str) -> Option<String> {
    let native = product.records.iter().enumerate().filter(|(_, record)| record.family.0 == RecordFamilyId::R210).find_map(|(index, record)| {
        let field = record.fields.iter().skip(1).step_by(2).position(|name| name.eq_ignore_ascii_case(key))? * 2 + 2;
        record.fields.get(field).map(|value| (value, product_path(&product.id, &format!("records[{index}].fields[{field}]"))))
    });
    let entry = match &product.configuration.attributes {
        SheetAttributes::Generic(attributes) => attributes.entries.iter().enumerate().find(|(_, entry)| entry.key.eq_ignore_ascii_case(key)),
        _ => None,
    };
    match (entry, native) {
        (Some((_, entry)), Some((value, path))) if entry.value != *value => Some(path),
        (Some((index, _)), _) => Some(attr_leaf_path(&product.id, &format!("entries[{index}].value"))),
        (None, native) => native.map(|(_, path)| path),
    }
}

/// 📚️ The values a keyed attribute admits.
pub fn attribute_options(key: &str) -> Vec<String> {
    if key == "dn" { VALVE_DN_SERIES.iter().map(u16::to_string).collect() } else { code_list_for_key(key).map(codes).unwrap_or_default() }
}

/// 🪪️ Takes the product group from record 100.
pub fn product_group_remedy(product: &CatalogueProduct) -> Remedy {
    let target = SubjectRef::new(&product.id, product_path(&product.id, "identity.productGroup"), copy("Product group", "Produktgruppe"));
    choice(target, identity_field(product, 2), copy("Enter the product group.", "Produktgruppe eintragen."))
}

/// 🧾️ Offers the admitted values of a mandatory attribute, or names the attribute the supplier has to deliver.
pub fn mandatory_attribute_remedy(product: &CatalogueProduct, key: &str) -> Remedy {
    let name = attribute_name(key);
    let (set, add) = (
        copy(format!("Enter {}.", name.en), format!("{} eintragen.", name.de)),
        copy(format!("Add {} to the attributes and to record 210, or import the complete supplier record.", name.en), format!("{} in den Attributen und in Satz 210 ergänzen oder den vollständigen Herstellersatz importieren.", name.de)),
    );
    match attribute_value_path(product, key) {
        Some(path) => choice(SubjectRef::new(&product.id, path, name), attribute_options(key), set),
        None => Remedy::advisory(
            SubjectRef::new(&product.id, product_path(&product.id, "configuration.attributes"), name),
            add,
        ),
    }
}

/// 🪞️ The value the native record gives an attribute.
pub enum RecordValue {
    Number { kind: QuantityKind, current: f64, required: f64 },
    Text(Option<String>),
}

/// 🪞️ One attribute whose configured value departs from its native record.
pub struct AttributeDifference {
    pub leaf: String,
    pub name: LocalizedCopy,
    pub value: RecordValue,
}

fn number(leaf: &str, en: &str, de: &str, kind: QuantityKind, current: f64, required: f64, tolerance: f64) -> Option<AttributeDifference> {
    (!((current - required).abs() < tolerance)).then(|| AttributeDifference { leaf: leaf.into(), name: copy(en, de), value: RecordValue::Number { kind, current, required } })
}

fn text(leaf: &str, en: &str, de: &str, current: &str, required: &str) -> Option<AttributeDifference> {
    (current != required).then(|| AttributeDifference { leaf: leaf.into(), name: copy(en, de), value: RecordValue::Text(Some(required.into())) })
}

/// 🪞️ Compares the configured attributes with those of the native records; `None` when they describe different kinds.
pub fn attribute_differences(configured: &SheetAttributes, derived: &SheetAttributes) -> Option<Vec<AttributeDifference>> {
    use QuantityKind::{Dimensionless, Length, Power, Temperature, Volume};
    let found: Vec<Option<AttributeDifference>> = match (configured, derived) {
        (SheetAttributes::ValveHeating(a), SheetAttributes::ValveHeating(b)) => vec![
            number("dn", "Nominal diameter DN", "Nennweite DN", Dimensionless, f64::from(a.dn), f64::from(b.dn), 0.5),
            number("kvsM3S", "Flow coefficient kvs", "Durchflusskoeffizient kvs", Volume, a.kvs_m3_s, b.kvs_m3_s, 1e-12),
            text("pressureClass", "Pressure class", "Druckstufe", &a.pressure_class, &b.pressure_class),
            text("connectionType", "Connection type", "Anschlussart", &a.connection_type, &b.connection_type),
            number("authorityMin", "Minimum authority", "Kleinste Ventilautorität", Dimensionless, a.authority_min, b.authority_min, 1e-12),
            number("authorityMax", "Maximum authority", "Größte Ventilautorität", Dimensionless, a.authority_max, b.authority_max, 1e-12),
        ],
        (SheetAttributes::Radiator(a), SheetAttributes::Radiator(b)) => vec![
            number("standardOutputW", "Standard output", "Normwärmeleistung", Power, a.standard_output_w, b.standard_output_w, 1e-9),
            number("heatExponentN", "Heat exponent n", "Heizexponent n", Dimensionless, a.heat_exponent_n, b.heat_exponent_n, 1e-9),
            number("lengthM", "Radiator length", "Heizkörperlänge", Length, a.length_m, b.length_m, 1e-9),
            number("heightM", "Radiator height", "Heizkörperhöhe", Length, a.height_m, b.height_m, 1e-9),
            number("depthM", "Radiator depth", "Heizkörpertiefe", Length, a.depth_m, b.depth_m, 1e-9),
            text("connectionType", "Connection type", "Anschlussart", &a.connection_type, &b.connection_type),
        ],
        (SheetAttributes::PumpHeating(a), SheetAttributes::PumpHeating(b)) => vec![
            number("dnSuction", "Suction DN", "Saugseitige DN", Dimensionless, f64::from(a.dn_suction), f64::from(b.dn_suction), 0.5),
            number("dnDischarge", "Discharge DN", "Druckseitige DN", Dimensionless, f64::from(a.dn_discharge), f64::from(b.dn_discharge), 0.5),
            number("nominalFlowM3S", "Nominal flow", "Nennvolumenstrom", Volume, a.nominal_flow_m3_s, b.nominal_flow_m3_s, 1e-12),
            number("nominalHeadM", "Nominal head", "Nennförderhöhe", Length, a.nominal_head_m, b.nominal_head_m, 1e-9),
            number("motorPowerW", "Motor power", "Motorleistung", Power, a.motor_power_w, b.motor_power_w, 1e-6),
            number("hydraulicEfficiency", "Hydraulic efficiency", "Hydraulischer Wirkungsgrad", Dimensionless, a.hydraulic_efficiency, b.hydraulic_efficiency, 1e-12),
            (a.qh_curve_ref != b.qh_curve_ref).then(|| AttributeDifference { leaf: "qhCurveRef".into(), name: copy("Q-H curve reference", "Q-H-Kennlinienreferenz"), value: RecordValue::Text(b.qh_curve_ref.clone()) }),
        ],
        (SheetAttributes::HeatGenerator(a), SheetAttributes::HeatGenerator(b)) => vec![
            number("nominalHeatOutputW", "Nominal heat output", "Nennwärmeleistung", Power, a.nominal_heat_output_w, b.nominal_heat_output_w, 1e-9),
            text("fuelType", "Fuel type", "Energieträger", &a.fuel_type, &b.fuel_type),
            number("flowTempMaxC", "Maximum flow temperature", "Maximale Vorlauftemperatur", Temperature, a.flow_temp_max_c, b.flow_temp_max_c, 1e-9),
            number("returnTempMinC", "Minimum return temperature", "Minimale Rücklauftemperatur", Temperature, a.return_temp_min_c, b.return_temp_min_c, 1e-9),
        ],
        (SheetAttributes::Generic(a), SheetAttributes::Generic(b)) => a
            .entries
            .iter()
            .enumerate()
            .map(|(index, entry)| {
                let held: Vec<_> = b.entries.iter().filter(|other| other.key.eq_ignore_ascii_case(&entry.key)).collect();
                (!held.iter().any(|other| other.value == entry.value)).then(|| AttributeDifference { leaf: format!("entries[{index}].value"), name: attribute_name(&entry.key), value: RecordValue::Text(held.first().map(|other| other.value.clone())) })
            })
            .collect(),
        _ => return None,
    };
    Some(found.into_iter().flatten().collect())
}

/// 🔤️ `(sheet, short key, key)`: the keys of record 210 that name one attribute.
const KEY_ALIASES: &[(u16, &str, &str)] = &[
    (3, "qn", "nominal_heat_output_w"),
    (4, "q", "nominal_flow_m3_s"),
    (4, "h", "nominal_head_m"),
    (4, "p", "motor_power_w"),
    (4, "eta", "hydraulic_efficiency"),
    (6, "phi", "standard_output_w"),
    (6, "heat_exponent_n", "n"),
    (6, "l", "length_m"),
    (6, "h", "height_m"),
    (6, "d", "depth_m"),
];

/// 🧾️ The key and value pairs of the records 210 in their order; the last key of a record may have no value.
fn keyed_fields(product: &CatalogueProduct) -> impl Iterator<Item = (String, &str)> {
    let named = move |key: &str| {
        let key = key.to_lowercase();
        KEY_ALIASES.iter().find(|(sheet, alias, _)| *sheet == product.sheet.0 && *alias == key).map_or(key, |(_, _, name)| (*name).to_owned())
    };
    let records = product.records.iter().filter(|record| record.family.0 == RecordFamilyId::R210);
    records.flat_map(|record| record.fields.get(1..).unwrap_or_default().chunks(2)).filter(|pair| pair[0].parse::<f64>().is_err()).map(move |pair| (named(&pair[0]), pair.get(1).map_or("", |value| value.trim())))
}

/// ⚔️ The keys to which the records 210 give two different values; only the last one reaches the attributes.
pub fn contradicting_keys(product: &CatalogueProduct) -> BTreeSet<String> {
    let number = |text: &str| text.replace(',', ".").parse::<f64>().ok();
    let mut held = BTreeMap::new();
    keyed_fields(product).filter(|(_, value)| !value.is_empty()).filter_map(|(key, value)| {
        let first = *held.entry(key.clone()).or_insert(value);
        (first != value && (number(first).is_none() || number(first) != number(value))).then_some(key)
    }).collect()
}

/// 🕳️ The attributes that agree with record 210 only because the value is missing on both sides, and the keys of record 210 the attributes leave out.
pub fn uncompared_attributes(product: &CatalogueProduct) -> Vec<SubjectRef> {
    let held: BTreeMap<String, &str> = keyed_fields(product).collect();
    let subject = |leaf: &str, name: LocalizedCopy| SubjectRef::new(&product.id, attr_leaf_path(&product.id, leaf), name);
    let typed: Vec<(&str, bool)> = match &product.configuration.attributes {
        SheetAttributes::ValveHeating(a) => vec![
            ("dn", a.dn == 0),
            ("kvsM3S", a.kvs_m3_s == 0.0),
            ("pressureClass", a.pressure_class.trim().is_empty()),
            ("connectionType", a.connection_type.trim().is_empty()),
            ("authorityMin", a.authority_min == 0.0 && held.get("authority_min").is_none_or(|value| value.is_empty())),
            ("authorityMax", a.authority_max == 0.0),
        ],
        SheetAttributes::Radiator(a) => vec![
            ("standardOutputW", a.standard_output_w == 0.0),
            ("heatExponentN", a.heat_exponent_n == 0.0),
            ("lengthM", a.length_m == 0.0),
            ("heightM", a.height_m == 0.0),
            ("depthM", a.depth_m == 0.0),
            ("connectionType", a.connection_type.trim().is_empty()),
        ],
        SheetAttributes::PumpHeating(a) => vec![
            ("dnSuction", a.dn_suction == 0),
            ("dnDischarge", a.dn_discharge == 0),
            ("nominalFlowM3S", a.nominal_flow_m3_s == 0.0),
            ("nominalHeadM", a.nominal_head_m == 0.0),
            ("motorPowerW", a.motor_power_w == 0.0),
            ("hydraulicEfficiency", a.hydraulic_efficiency == 0.0),
        ],
        SheetAttributes::HeatGenerator(a) => vec![
            ("nominalHeatOutputW", a.nominal_heat_output_w == 0.0),
            ("fuelType", a.fuel_type.trim().is_empty()),
            ("flowTempMaxC", a.flow_temp_max_c == 0.0),
            ("returnTempMinC", a.return_temp_min_c == 0.0),
        ],
        SheetAttributes::Generic(a) => {
            let blank = a.entries.iter().enumerate().filter(|(_, entry)| entry.value.trim().is_empty()).map(|(index, entry)| subject(&format!("entries[{index}].value"), attribute_name(&entry.key)));
            let left_out = held.keys().filter(|key| !a.entries.iter().any(|entry| entry.key.eq_ignore_ascii_case(key))).map(|key| subject("entries", attribute_name(key)));
            return blank.chain(left_out).collect();
        }
    };
    typed.into_iter().filter(|(_, blank)| *blank).map(|(leaf, _)| subject(leaf, attribute_field_name(leaf))).collect()
}

/// 🔀️ Moves the product to the sheet of its attributes, or reads the attributes again from the native records.
pub fn attribute_kind_remedies(product: &CatalogueProduct) -> Vec<Remedy> {
    let sheet = match product.configuration.attributes {
        SheetAttributes::ValveHeating(_) => Some(2),
        SheetAttributes::HeatGenerator(_) => Some(3),
        SheetAttributes::PumpHeating(_) => Some(4),
        SheetAttributes::Radiator(_) => Some(6),
        SheetAttributes::Generic(_) => None,
    };
    let moved = sheet.map(|sheet: u16| Remedy::one_of(SubjectRef::new(&product.id, product_path(&product.id, "sheet"), copy("Product sheet", "Produktblatt")), vec![sheet.to_string()], copy(format!("Assign the product to sheet {sheet}, which its attributes describe."), format!("Produkt Blatt {sheet} zuordnen, das seine Attribute beschreiben."))));
    let read = Remedy::advisory(SubjectRef::new(&product.id, attr_leaf_path(&product.id, "kind"), copy("Attribute kind", "Attributart")), copy("Press `Read attributes from the native records` in the window `Sheet attributes`.", "Im Fenster `Blattmerkmale` die Schaltfläche `Attribute aus den nativen Datensätzen lesen` betätigen."));
    moved.into_iter().chain([read]).collect()
}

/// 🔀️ Whether the attributes are of the kind the sheet describes.
pub fn attribute_kind_fits(product: &CatalogueProduct) -> bool {
    product.configuration.attributes.kind() == attributes_from_records(product.sheet, &product.records).kind()
}

/// 🪞️ Takes the value of the native record over into every attribute that departs from it.
pub fn difference_remedies(product: &CatalogueProduct, differences: Vec<AttributeDifference>) -> Vec<Remedy> {
    let action = |name: &LocalizedCopy| copy(format!("Take {} from record 210.", name.en), format!("{} aus Satz 210 übernehmen.", name.de));
    let (mut writes, mut out) = (Vec::new(), Vec::new());
    for AttributeDifference { leaf, name, value } in differences {
        let act = action(&name);
        let target = SubjectRef::new(&product.id, attr_leaf_path(&product.id, &leaf), name);
        match value {
            RecordValue::Number { kind, current, required } => writes.push(Write { target, kind, current, required }),
            RecordValue::Text(value) => out.push(choice(target, value.into_iter().filter(|held| !held.is_empty()).collect(), act)),
        }
    }
    if writes.is_empty() {
        return out;
    }
    let target = SubjectRef::new(&product.id, product_path(&product.id, "configuration.attributes"), copy("Attributes", "Attribute"));
    let mut remedies = joint(target, writes, copy("Take the values from record 210.", "Werte aus Satz 210 übernehmen."));
    remedies.append(&mut out);
    remedies
}

/// 📈️ How the heights of a curve have to run.
#[derive(Clone, Copy, PartialEq)]
pub enum Course {
    Rising,
    Falling,
    Free,
}

/// 📈️ Moves every point that runs back onto the last admissible value before it.
pub fn curve_order_remedies(curve_id: &str, curve: &CharacteristicCurve, course: Course, action: LocalizedCopy) -> Vec<Remedy> {
    let mut writes = Vec::new();
    let mut reached: Option<(f64, f64)> = None;
    for (index, point) in curve.points.iter().enumerate() {
        let (x, y) = reached.map_or((point.x, point.y), |(x, y)| {
            (point.x.max(x), match course {
                Course::Rising => point.y.max(y),
                Course::Falling => point.y.min(y),
                Course::Free => point.y,
            })
        });
        for (axis, current, required) in [("x", point.x, x), ("y", point.y, y)] {
            if current != required {
                writes.push(Write { target: curve_point_subject(curve_id, index, axis), kind: QuantityKind::Dimensionless, current, required });
            }
        }
        reached = Some((x, y));
    }
    joint(curve_subject(curve_id), writes, action)
}

pub fn curve_subject(curve_id: &str) -> SubjectRef {
    SubjectRef::new(curve_id, format!("curves[id={curve_id}].points"), copy("Curve points", "Kennlinienpunkte"))
}

pub fn curve_point_subject(curve_id: &str, index: usize, axis: &str) -> SubjectRef {
    SubjectRef::new(curve_id, curve_point_path(curve_id, index, axis), copy(format!("Point {} {axis}", index + 1), format!("Punkt {} {axis}", index + 1)))
}

/// 📏️ Compares a curve unit with the units a sheet admits (symbol, difference flag, SI factor): the met conditions of three, whether the factor contradicts an admitted symbol, and a repair for each other condition.
pub fn unit_conditions(curve_id: &str, axis: &str, unit: &VdiUnit, admitted: &[(&str, bool, f64)]) -> (usize, bool, Vec<Remedy>) {
    let subject = |leaf: &str, en: &str, de: &str| SubjectRef::new(curve_id, format!("curves[id={curve_id}].{axis}Unit.{leaf}"), copy(format!("{} {en}", axis.to_uppercase()), format!("{}-{de}", axis.to_uppercase())));
    let row = admitted.iter().find(|(symbol, _, _)| *symbol == unit.symbol.replace('³', "3"));
    let (_, delta, factor) = row.or(admitted.iter().find(|(_, difference, _)| *difference == unit.delta)).or(admitted.first()).copied().unwrap_or(("", false, 1.0));
    let mut remedies = Vec::new();
    if row.is_none() {
        let fitting = admitted.iter().filter(|(_, difference, _)| *difference == delta);
        remedies.push(choice(subject("symbol", "unit symbol", "Einheitenzeichen"), fitting.map(|(symbol, _, _)| (*symbol).to_owned()).collect(), copy("Choose an admitted unit.", "Zugelassene Einheit wählen.")));
    }
    let flag = |set: bool| Quantity::new(QuantityKind::Dimensionless, if set { 1.0 } else { 0.0 });
    if unit.delta != delta {
        remedies.push(Remedy::exactly(subject("delta", "is a difference", "Wert ist eine Differenz"), flag(unit.delta), flag(delta), if delta { copy("Mark the values as differences.", "Werte als Differenzen kennzeichnen.") } else { copy("Mark the values as absolute.", "Werte als absolut kennzeichnen.") }));
    }
    let contradicts = row.is_some() && !((unit.si_factor / factor - 1.0).abs() <= 1e-6);
    if contradicts || !(unit.si_factor > 0.0) {
        remedies.push(Remedy::exactly(subject("siFactor", "factor to SI", "Faktor nach SI"), Quantity::new(QuantityKind::Dimensionless, unit.si_factor), Quantity::new(QuantityKind::Dimensionless, factor), copy("Set the conversion factor of the unit.", "Umrechnungsfaktor der Einheit setzen.")));
    }
    (3 - remedies.len(), contradicts, remedies)
}
//#endregion 🩹️Remedies
//#endregion 🔖️ComplianceReport

/// 🗓️ Year and month of a file date of the form YYYY-MM-DD from 1990 to 2100, or nothing for any other text.
pub fn file_month(created: &str) -> Option<(u16, u8)> {
    let parts: Vec<&str> = created.split('-').collect();
    let [year, month, day] = parts[..] else { return None };
    if [year, month, day].iter().any(|part| part.is_empty() || !part.chars().all(|digit| digit.is_ascii_digit())) {
        return None;
    }
    let (year, month, day) = (year.parse().ok()?, month.parse().ok()?, day.parse::<u8>().ok()?);
    ((1990..=2100).contains(&year) && (1..=12).contains(&month) && (1..=31).contains(&day)).then_some((year, month))
}

/// 🗓️ Both dates and why their order is not judged: this program held two rules for it that contradict each other, and no source was read for either.
pub fn date_rules(document: &Vdi3805Snapshot) -> LocalizedCopy {
    let (created, stamp) = (&document.catalog.file.created, document.correction_as_of);
    copy(
        format!("The file is dated `{created}`, the correction date is {:04}-{:02}. Not judged: this program held two rules that contradict each other. One allowed a file up to twelve months newer than the correction date, the other none that is newer. No source read so far gives either.", stamp.year, stamp.month),
        format!("Das Dateidatum ist `{created}`, der Berichtigungsstand ist {:04}-{:02}. Nicht bewertet: Dieses Programm hatte zwei Regeln, die einander widersprechen. Die eine erlaubte eine Datei, die bis zu zwölf Monate neuer ist als der Berichtigungsstand, die andere keine neuere. Keine bisher gelesene Quelle nennt eine davon.", stamp.year, stamp.month),
    )
}

/// 📖️ Leaves a check open that rests on a value or rule only this program holds, whether the entry meets it or not: the printed sheet may allow what this program does not. Limit, utilisation and remedies stay.
pub fn unsourced(mut check: CheckResult, en: &str, de: &str) -> CheckResult {
    if matches!(check.status, CheckStatus::Pass | CheckStatus::Warning | CheckStatus::Fail) {
        check.status = CheckStatus::UnverifiedBasis;
        check.explanation = copy(
            format!("{} No source read so far gives {en}. The check stays open.", check.explanation.en),
            format!("{} Keine bisher gelesene Quelle nennt {de}. Der Nachweis bleibt offen.", check.explanation.de),
        );
    }
    check
}

/// ⚖️ As [`unsourced`], unless the entries contradict each other or physics: `proven` keeps the failure.
pub fn unsourced_unless(proven: bool, check: CheckResult, en: &str, de: &str) -> CheckResult {
    if proven { check } else { unsourced(check, en, de) }
}

/// 📇️ Judges a check by the registry rows that hold its limits and cites them: while one is unverified the check stays open, whether the entry meets the limit or not. `proven` keeps a failure that the entries prove themselves.
pub fn rests_on_rows(proven: bool, mut check: CheckResult, rows: &[&str]) -> CheckResult {
    if check.status == CheckStatus::Fail && !proven && !rows.iter().all(|row| ndp_is_verified_for(row, check.annex)) {
        check.status = CheckStatus::UnverifiedBasis;
    }
    check.citing(rows)
}

/// 🏷️ The labels of entries in running text.
pub fn labels(entries: &[SubjectRef]) -> LocalizedCopy {
    let joined = |pick: fn(&LocalizedCopy) -> &str| entries.iter().map(|entry| pick(&entry.label)).collect::<Vec<_>>().join(", ");
    copy(joined(|label| &label.en), joined(|label| &label.de))
}

/// 🕳️ Leaves a check open that rests on missing entries and names each of them; 0 is never a true value there, so no statement clears it.
pub fn left_open(check: CheckBuilder, entries: Vec<SubjectRef>) -> CheckBuilder {
    if entries.is_empty() {
        return check;
    }
    let LocalizedCopy { en, de } = labels(&entries);
    let check = check.evidence_only(CheckStatus::UnverifiedBasis).explanation(copy(format!("Not entered: {en}. The check stays open."), format!("Nicht eingetragen: {de}. Der Nachweis bleibt offen.")));
    entries.into_iter().fold(check, |check, entry| {
        let action = copy(format!("Enter the value: {}.", entry.label.en), format!("Wert eintragen: {}.", entry.label.de));
        check.remedy(Remedy::advisory(entry, action))
    })
}

/// 0️⃣ Leaves a check open that rests on entries of 0 which can also be meant; the document's statement about an entry clears that entry.
pub fn open_unless_stated(check: CheckBuilder, document: &Vdi3805Snapshot, entries: Vec<SubjectRef>) -> CheckBuilder {
    let paths: Vec<_> = entries.iter().map(|entry| entry.path.clone()).collect();
    let named = |id: &str| paths.iter().any(|path| path.split_once("[id=").and_then(|(_, rest)| rest.split_once(']')).is_some_and(|(row, _)| row == id));
    rests_on_zeros(check, entries, document.stated(), ZERO_PATHS, || document.zero_entries_of(named))
}

/// 📈️ Leaves the shape check of a curve open while points are missing, or while a point rests on a 0 nobody stated.
pub fn open_curve(check: CheckBuilder, document: &Vdi3805Snapshot, curve_id: &str, curve: &CharacteristicCurve, closed_start: bool) -> CheckBuilder {
    let entries = blank_curve_entries(curve_id, curve, closed_start);
    if curve.points.len() < 2 {
        return left_open(check, entries);
    }
    open_unless_stated(check, document, entries)
}

/// 📍️ The axes of a curve point whose 0 can be a forgotten entry; x = 0 is the start of the curve only at the first point, and y = 0 belongs there only when `closed_start`.
pub fn blank_axes(curve_id: &str, index: usize, point: &CurvePoint, closed_start: bool) -> Vec<SubjectRef> {
    let start = index == 0 && point.x == 0.0;
    [("x", point.x == 0.0 && !start), ("y", point.y == 0.0 && !(start && closed_start))].into_iter().filter(|(_, blank)| *blank).map(|(axis, _)| curve_point_subject(curve_id, index, axis)).collect()
}

/// 📈️ The entries a curve still needs before its shape can pass: at least two points, and no point with a possibly forgotten axis.
pub fn blank_curve_entries(curve_id: &str, curve: &CharacteristicCurve, closed_start: bool) -> Vec<SubjectRef> {
    if curve.points.len() < 2 {
        return vec![SubjectRef::new(curve_id, format!("curves[id={curve_id}].points"), copy("Curve points (at least two)", "Kennlinienpunkte (mindestens zwei)"))];
    }
    curve.points.iter().enumerate().flat_map(|(index, point)| blank_axes(curve_id, index, point, closed_start)).collect()
}
