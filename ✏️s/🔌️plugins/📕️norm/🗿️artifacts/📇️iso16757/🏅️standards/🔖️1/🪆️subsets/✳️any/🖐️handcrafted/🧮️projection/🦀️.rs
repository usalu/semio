//! 🧮️ ISO 16757 projections of the handcrafted windows: pure functions of the catalogue snapshot that fix what each window lists; the windows only draw them and the language-agnostic fixture states the numbers.

use semio_framework_value::{DslValue, ToValue};
use semio_plugin::{InteractionTopology, TopologyNode};
use semio_s_artifact_norm_iso16757_model::part_1::{Product, ProductVariant, PropertyKind};
use semio_s_artifact_norm_iso16757_scene::words;
use semio_s_plugin_norm_structural_scene::projection_kit::base_id;
use semio_s_artifact_norm_iso16757_model::{CatalogueValue, Iso16757Snapshot, Names};
use semio_ui_locale::Locale;

/// 🌐️ The name of `names` in `locale`: the alternative of that language, else the preferred text.
pub fn name_of(names: &Names, locale: Locale) -> String {
    shown_name(names, locale).0.to_owned()
}

/// ✏️ The name [`name_of`] shows with its path below `names`, so a rename changes the text the reader sees.
pub fn shown_name(names: &Names, locale: Locale) -> (&str, String) {
    let wanted = if locale == Locale::De { "de" } else { "en" };
    let preferred = (names.preferred.text.as_str(), "preferred.text".to_owned());
    if names.preferred.locale == wanted {
        return preferred;
    }
    names.alternatives.iter().position(|text| text.locale == wanted).map_or(preferred, |index| (names.alternatives[index].text.as_str(), format!("alternatives[{index}].text")))
}

/// 🔢️ A catalogue value as the sheet shows it: decimals in the notation of `locale`, quantities with their unit symbol.
pub fn value_text(value: &CatalogueValue, locale: Locale) -> String {
    let number = |value: f64| semio_s_plugin_norm_app_surface::handcrafted_panels::number_text(value, locale);
    match value {
        CatalogueValue::Boolean { value } => semio_s_plugin_norm_app_surface::chrome(if *value { "yes" } else { "no" }, if *value { "ja" } else { "nein" }, locale).to_string(),
        CatalogueValue::Integer { value } => value.to_string(),
        CatalogueValue::Decimal { value } => number(*value),
        CatalogueValue::Text { value } | CatalogueValue::Identifier { value } | CatalogueValue::Enumeration { value } | CatalogueValue::Controlled { value, .. } => value.clone(),
        CatalogueValue::Quantity { value, unit } => format!("{} {}", number(*value), unit.symbol),
        CatalogueValue::Range { min, max, unit } => format!("{} … {}{}", number(*min), number(*max), unit.as_ref().map_or_else(String::new, |unit| format!(" {}", unit.symbol))),
        CatalogueValue::Null { .. } => "–".to_owned(),
        CatalogueValue::Reference { target_id } => target_id.clone(),
        CatalogueValue::List { items } => items.iter().map(|item| value_text(item, locale)).collect::<Vec<_>>().join(", "),
    }
}

/// 🧭️ Whether `id` can stand inside a `[id=…]` path selector.
pub fn selector_safe(id: &str) -> bool {
    !id.is_empty() && !id.contains(['.', '[', ']', '='])
}

//#region 🔖️Hierarchy
/// 🏷️ The level of the class hierarchy a row stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Group,
    Class,
    Series,
    Product,
}

impl Kind {
    /// 🗂️ The outliner collection of the kind, the first segment of the row address.
    pub fn collection(self) -> &'static str {
        match self {
            Self::Group => "productGroups",
            Self::Class => "productClasses",
            Self::Series => "productSeries",
            Self::Product => "products",
        }
    }

    /// 🏷️ The term of ISO 16757-1 for the kind.
    pub fn term(self, locale: Locale) -> &'static str {
        let (en, de) = match self {
            Self::Group => ("Product group", "Produktgruppe"),
            Self::Class => ("Product class", "Produktklasse"),
            Self::Series => ("Product series", "Produktserie"),
            Self::Product => ("Product", "Produkt"),
        };
        if locale == Locale::De { de } else { en }
    }
}

/// 🌳️ One row of the class hierarchy: group, class, series or product with its depth and its counts.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub kind: Kind,
    pub id: String,
    pub depth: usize,
    pub name: String,
    pub detail: String,
}

const MAX_DEPTH: usize = 16;

/// 🔢️ `number` with its noun in `locale`, `one` for exactly 1.
pub fn counted(number: usize, one: words::Word, many: words::Word, locale: Locale) -> String {
    in_language(words::counted(number, one, many), locale)
}

/// 🌐️ The text of `locale` out of an English and German pair.
pub fn in_language((en, de): (String, String), locale: Locale) -> String {
    if locale == Locale::De { de } else { en }
}

fn class_entries(document: &Iso16757Snapshot, class_id: &str, depth: usize, locale: Locale, seen: &mut Vec<String>, out: &mut Vec<Entry>) {
    let catalogue = &document.catalogue;
    let Some(class) = catalogue.product_classes.iter().find(|class| class.id == class_id) else { return };
    if depth > MAX_DEPTH || seen.contains(&class.id) {
        return;
    }
    seen.push(class.id.clone());
    let series: Vec<_> = catalogue.product_series.iter().filter(|series| series.class_id == class.id).collect();
    let required = counted(class.required_property_ids.len(), ("required property", "Pflichtmerkmal"), ("required properties", "Pflichtmerkmale"), locale);
    out.push(Entry { kind: Kind::Class, id: class.id.clone(), depth, name: name_of(&class.names, locale), detail: format!("{required}, {}", counted(series.len(), ("series", "Serie"), ("series", "Serien"), locale)) });
    for child in catalogue.product_classes.iter().filter(|child| child.parent_id.as_deref() == Some(class.id.as_str())) {
        class_entries(document, &child.id, depth + 1, locale, seen, out);
    }
    for series in series {
        let products: Vec<_> = catalogue.products.iter().filter(|product| product.series_id == series.id).collect();
        out.push(Entry { kind: Kind::Series, id: series.id.clone(), depth: depth + 1, name: name_of(&series.names, locale), detail: counted(products.len(), ("product", "Produkt"), ("products", "Produkte"), locale) });
        for product in products {
            out.push(Entry { kind: Kind::Product, id: product.id.clone(), depth: depth + 2, name: name_of(&product.names, locale), detail: counted(product.variants.len(), ("variant", "Variante"), ("variants", "Varianten"), locale) });
        }
    }
}

/// 🌳️ The class hierarchy in reading order: every group, its root classes, their subclasses, series and products; classes outside every group follow so nothing is hidden.
pub fn hierarchy(document: &Iso16757Snapshot, locale: Locale) -> Vec<Entry> {
    let catalogue = &document.catalogue;
    let mut out = Vec::new();
    let mut seen = Vec::new();
    for group in &catalogue.product_groups {
        let roots: Vec<_> = catalogue.product_classes.iter().filter(|class| class.group_id == group.id && class.parent_id.is_none()).collect();
        out.push(Entry { kind: Kind::Group, id: group.id.clone(), depth: 0, name: name_of(&group.names, locale), detail: counted(roots.len(), ("root class", "Wurzelklasse"), ("root classes", "Wurzelklassen"), locale) });
        for class in roots {
            class_entries(document, &class.id, 1, locale, &mut seen, &mut out);
        }
    }
    for class in &catalogue.product_classes {
        class_entries(document, &class.id, 1, locale, &mut seen, &mut out);
    }
    out
}

/// 🎯️ What the selection points at: the product the sheet shows, the class the hierarchy marks and the geometry object the preview, the ports and the downloads show.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Focus {
    pub product: Option<String>,
    pub class: Option<String>,
    pub geometry: Option<String>,
}

/// 📦️ The first product drawn with the geometry object `id`: through one of its variants, else through its series.
fn first_product_of_geometry(document: &Iso16757Snapshot, id: &str) -> Option<String> {
    let catalogue = &document.catalogue;
    catalogue.products.iter().find(|product| product.variants.iter().any(|variant| variant.geometry_id.as_deref() == Some(id))).map(|product| product.id.clone())
        .or_else(|| catalogue.product_series.iter().filter(|series| series.geometry_id.as_deref() == Some(id)).find_map(|series| first_product_of_series(document, &series.id)))
}

fn first_product_of_series(document: &Iso16757Snapshot, series_id: &str) -> Option<String> {
    document.catalogue.products.iter().find(|product| product.series_id == series_id).map(|product| product.id.clone())
}

/// 🎯️ The focus of the selected entity ids: the first product, series, class or geometry object they name, a part of a geometry object standing for the object; with no usable selection the first product of the catalogue.
pub fn focus(document: &Iso16757Snapshot, selected: &[String]) -> Focus {
    let catalogue = &document.catalogue;
    let mut found = Focus::default();
    for id in selected {
        if found.product.is_none() {
            found.product = catalogue.products.iter().find(|product| product.id == *id).map(|product| product.id.clone())
                .or_else(|| first_product_of_series(document, id))
                .or_else(|| catalogue.product_classes.iter().find(|class| class.id == *id).and_then(|class| catalogue.product_series.iter().filter(|series| series.class_id == class.id).find_map(|series| first_product_of_series(document, &series.id))))
                .or_else(|| first_product_of_geometry(document, base_id(id)));
        }
        if found.class.is_none() {
            found.class = catalogue.product_classes.iter().find(|class| class.id == *id).map(|class| class.id.clone());
        }
        if found.geometry.is_none() {
            found.geometry = Some(base_id(id)).filter(|id| document.geometry.objects.contains_key(*id)).map(str::to_owned);
        }
    }
    if found.product.is_none() {
        found.product = catalogue.products.first().map(|product| product.id.clone());
    }
    if found.class.is_none() {
        found.class = found.product.as_deref().and_then(|id| class_of(document, id));
    }
    if found.geometry.is_none() {
        found.geometry = found.product.as_deref().and_then(|id| geometry_of(document, id));
    }
    found
}

/// 🏷️ The product class of a product, through its series.
pub fn class_of(document: &Iso16757Snapshot, product_id: &str) -> Option<String> {
    let product = document.catalogue.products.iter().find(|product| product.id == product_id)?;
    document.catalogue.product_series.iter().find(|series| series.id == product.series_id).map(|series| series.class_id.clone())
}

const TYPE5_VARIANTS: &str = "type5-variants";
const TYPE5_VARIANT_COLLECTION: &str = "type5-variants.";

/// 🗂️ The interaction collection for one product's Type 5 variant targets.
pub fn type5_variant_collection(product_id: &str) -> String {
    format!("{TYPE5_VARIANT_COLLECTION}{product_id}")
}

/// 🎯️ Resolves the selected Type 5 variant together with its owning product.
pub fn picked_type5_variant<'a>(document: &'a Iso16757Snapshot, picked: &[String]) -> Option<(&'a Product, &'a ProductVariant)> {
    picked.iter().find_map(|address| {
        let segments = semio_os_kernel::wire::decode_scoped_identity(address).ok().or_else(|| {
            let (base, _) = address.split_once('#')?;
            semio_os_kernel::wire::decode_scoped_identity(base).ok()
        })?;
        let [collection, variant_id] = segments.as_slice() else { return None };
        let product_id = collection.strip_prefix(TYPE5_VARIANT_COLLECTION)?;
        let product = document.catalogue.products.iter().find(|product| product.id == product_id)?;
        let variant = product.variants.iter().find(|variant| variant.id == *variant_id)?;
        Some((product, variant))
    })
}

/// 🎛️ Keeps the selected variant's product in focus in the sheet and its geometry object in the geometry and ports views.
pub fn focus_from_picks(document: &Iso16757Snapshot, picked: &[String]) -> Focus {
    if let Some((product, variant)) = picked_type5_variant(document, picked) {
        let geometry = variant.geometry_id.clone().filter(|id| document.geometry.objects.contains_key(id.as_str())).or_else(|| geometry_of(document, &product.id));
        return Focus { class: class_of(document, &product.id), product: Some(product.id.clone()), geometry };
    }
    focus(document, &semio_s_plugin_norm_app_surface::handcrafted_panels::picked_ids(picked))
}
//#endregion 🔖️Hierarchy

//#region 🔖️Rows
/// 🌳️ The outline tree of a catalogue: the catalogue lists lifted to the top level beside the geometry objects (the object map flattened to rows) and the dictionary lists, so every registry collection is a top-level list of rows with an `id`.
pub fn tree_of(document: &Iso16757Snapshot) -> DslValue {
    let tree = document.to_value();
    let lifted = |path: &[&str]| path.iter().try_fold(&tree, |value, key| value.get(key)).cloned().unwrap_or(DslValue::Array(Vec::new()));
    let objects = match lifted(&["geometry", "objects"]) {
        DslValue::Object(entries) => DslValue::Array(entries.into_iter().map(|(_, row)| row).collect()),
        other => other,
    };
    DslValue::object([
        ("productGroups".to_string(), lifted(&["catalogue", "productGroups"])),
        ("productClasses".to_string(), lifted(&["catalogue", "productClasses"])),
        ("productSeries".to_string(), lifted(&["catalogue", "productSeries"])),
        ("products".to_string(), lifted(&["catalogue", "products"])),
        ("productIndexes".to_string(), lifted(&["catalogue", "productIndexes"])),
        ("propertyDefinitions".to_string(), lifted(&["catalogue", "propertyDefinitions"])),
        ("geometryObjects".to_string(), objects),
        ("subjects".to_string(), lifted(&["dictionary", "subjects"])),
    ])
}

/// 🗺️ The interaction topology of `domain` with every row the windows and the outline select: the rows of [`tree_of`] that the outline filter admits, each followed by the rows nested in it and, for a product, by its Type 5 targets. The shared topology reads the lists at the top level of the document, where the catalogue has none, and the framework drops the selection of an address that is not in it.
pub fn with_rows(mut topology: InteractionTopology, domain: &str, document: &Iso16757Snapshot) -> InteractionTopology {
    use semio_s_plugin_norm_app_surface::{collection_rows, nested_rows, row_address, visible_rows};
    let visible: Option<std::collections::HashSet<String>> = visible_rows(domain).map(|ids| ids.into_iter().collect());
    let tree = tree_of(document);
    let DslValue::Object(lists) = &tree else { return topology };
    let ordered = &mut topology.domains.entry(domain.to_owned()).or_default().ordered;
    let mut known: std::collections::HashSet<String> = ordered.iter().map(|node| node.id.clone()).collect();
    let mut add = |id: Option<String>, granularity: &str| {
        if let Some(id) = id.filter(|id| known.insert(id.clone())) {
            ordered.push(TopologyNode { id, granularity: granularity.to_owned(), parent: None });
        }
    };
    for (collection, items) in lists.iter().filter_map(|(collection, list)| Some((collection, list.as_array()?))) {
        for row in collection_rows(collection, items, "").iter().filter(|row| visible.as_ref().is_none_or(|ids| ids.contains(&row.id))) {
            add(row_address(row), collection);
            nested_rows(row).iter().for_each(|(nested, row)| add(row_address(row), nested));
            if collection == Kind::Product.collection() {
                let targets = type5_variant_collection(&row.id);
                for variant in document.catalogue.products[row.index].variants.iter().filter(|variant| !variant.id.is_empty()) {
                    add(semio_os_kernel::wire::encode_scoped_identity(&[&targets, &variant.id]).ok(), TYPE5_VARIANTS);
                }
            }
        }
    }
    topology
}
//#endregion 🔖️Rows

//#region 🔖️Sheet
/// 🧾️ One property of the property sheet: its definition, whether the class requires it and its value per variant.
#[derive(Clone, Debug, PartialEq)]
pub struct PropertyRow {
    pub id: String,
    pub name: String,
    pub unit: String,
    pub required: bool,
    pub kind: &'static str,
    pub values: Vec<(String, String)>,
}

fn kind_term(kind: &PropertyKind, locale: Locale) -> &'static str {
    let (en, de) = match kind {
        PropertyKind::Static => ("static", "statisch"),
        PropertyKind::Dynamic => ("dynamic", "dynamisch"),
        PropertyKind::Selection => ("selection", "Auswahl"),
        PropertyKind::External => ("external", "extern"),
    };
    if locale == Locale::De { de } else { en }
}

/// 🧾️ The properties of a product in the order the class names them (required first, then optional), then every other property its variants carry; each with its value per variant, `–` where the variant has none.
pub fn property_rows(document: &Iso16757Snapshot, product_id: &str, locale: Locale) -> Vec<PropertyRow> {
    let catalogue = &document.catalogue;
    let Some(product) = catalogue.products.iter().find(|product| product.id == product_id) else { return Vec::new() };
    let series = catalogue.product_series.iter().find(|series| series.id == product.series_id);
    let class = series.and_then(|series| catalogue.product_classes.iter().find(|class| class.id == series.class_id));
    let mut ids: Vec<(String, bool)> = class.map(|class| class.required_property_ids.iter().map(|id| (id.clone(), true)).chain(class.optional_property_ids.iter().map(|id| (id.clone(), false))).collect()).unwrap_or_default();
    let carried = product.variants.iter().flat_map(|variant| variant.property_values.iter()).chain(product.static_properties.iter()).map(|value| value.definition_id.clone());
    for id in carried {
        if !ids.iter().any(|(known, _)| *known == id) {
            ids.push((id, false));
        }
    }
    ids.into_iter()
        .map(|(id, required)| {
            let definition = catalogue.property_definitions.iter().find(|definition| definition.id == id);
            let values = product
                .variants
                .iter()
                .map(|variant| {
                    let held = variant.property_values.iter().find(|value| value.definition_id == id).map(|value| &value.value)
                        .or_else(|| product.static_properties.iter().find(|value| value.definition_id == id).map(|value| &value.value))
                        .or_else(|| series.and_then(|series| series.shared_property_values.get(&id)));
                    (variant.article_number.clone().unwrap_or_else(|| variant.id.clone()), held.map_or_else(|| "–".to_owned(), |value| value_text(value, locale)))
                })
                .collect();
            PropertyRow {
                name: definition.map_or_else(|| id.clone(), |definition| name_of(&definition.names, locale)),
                unit: definition.and_then(|definition| definition.unit.as_ref()).map_or_else(String::new, |unit| unit.symbol.clone()),
                kind: definition.map_or("", |definition| kind_term(&definition.kind, locale)),
                id,
                required,
                values,
            }
        })
        .collect()
}
//#endregion 🔖️Sheet

//#region 🔖️Ports
/// 🔌️ One connection port of a geometry object (ISO 16757-2): medium, type, position and direction in metres.
#[derive(Clone, Debug, PartialEq)]
pub struct PortRow {
    pub object: String,
    pub id: String,
    pub medium: String,
    pub port_type: String,
    pub position: [f64; 3],
    pub direction: [f64; 3],
}

/// 🧊️ The geometry object of a product: its first variant that names one, else its series.
pub fn geometry_of(document: &Iso16757Snapshot, product_id: &str) -> Option<String> {
    let product = document.catalogue.products.iter().find(|product| product.id == product_id)?;
    product.variants.iter().find_map(|variant| variant.geometry_id.clone()).or_else(|| document.catalogue.product_series.iter().find(|series| series.id == product.series_id).and_then(|series| series.geometry_id.clone())).filter(|id| document.geometry.objects.contains_key(id))
}

/// 🔌️ The ports of a geometry object in document order.
pub fn port_rows(document: &Iso16757Snapshot, geometry_id: &str) -> Vec<PortRow> {
    document.geometry.objects.get(geometry_id).map(|object| object.ports.iter().map(|port| PortRow { object: geometry_id.to_owned(), id: port.id.clone(), medium: port.medium.clone(), port_type: port.port_type.clone(), position: port.position, direction: port.direction }).collect()).unwrap_or_default()
}

/// 🗣️ The English and German word of a model token from `table`, the token itself when it is not listed.
fn token_word(table: &[(&str, &str, &str)], token: &str, locale: Locale) -> String {
    word_or_token(table.iter().find(|(wire, _, _)| *wire == token).map(|(_, en, de)| (*en, *de)), token, locale)
}

/// 🗣️ `word` in `locale`, the model token itself when there is no word for it.
fn word_or_token(word: Option<(&str, &str)>, token: &str, locale: Locale) -> String {
    word.map_or_else(|| token.to_owned(), |(en, de)| semio_s_plugin_norm_app_surface::chrome(en, de, locale))
}

/// 💧️ The word of a port medium of ISO 16757-2 §5.5.
pub fn medium_word(medium: &str, locale: Locale) -> String {
    word_or_token(words::medium(medium), medium, locale)
}

/// 🔌️ The word of a port type of ISO 16757-2 §5.5.
pub fn port_type_word(port_type: &str, locale: Locale) -> String {
    word_or_token(words::port_type(port_type), port_type, locale)
}

/// 🧱️ The word of a body primitive kind of ISO 16757-2.
pub fn shape_word(kind: &str, locale: Locale) -> String {
    word_or_token(words::shape(kind), kind, locale)
}

/// 📏️ The word of a body primitive dimension.
pub fn dimension_word(name: &str, locale: Locale) -> String {
    token_word(&[("width", "width", "Breite"), ("height", "height", "Höhe"), ("depth", "depth", "Tiefe"), ("radius", "radius", "Radius")], name, locale)
}

/// 🧭️ The axis a direction points along, `+x`, `-y`, `+z`, or `–` for the zero vector.
pub fn facing(direction: [f64; 3]) -> String {
    let (axis, value) = direction.iter().enumerate().fold((0, 0.0_f64), |best, (axis, value)| if value.abs() > best.1.abs() { (axis, *value) } else { best });
    if value == 0.0 { "–".to_owned() } else { format!("{}{}", if value > 0.0 { '+' } else { '-' }, ["x", "y", "z"][axis]) }
}
//#endregion 🔖️Ports

#[cfg(test)]
#[path = "../🧪️tests/🗣️names-and-counts/🦀️.rs"]
mod names_and_counts;
