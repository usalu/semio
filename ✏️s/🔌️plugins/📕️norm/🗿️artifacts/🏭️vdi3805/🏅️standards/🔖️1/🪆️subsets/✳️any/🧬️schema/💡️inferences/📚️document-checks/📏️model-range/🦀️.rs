//! 📏️ Model range: how many entries of each list this program assesses. A file from outside may hold any number of them, so a longer list stops the evaluation before the first check and leaves one open row that names the field. The bounds belong to this program, not to VDI 3805.

use super::*;

/// 📏️ One bounded quantity of a document: the field that holds most of it, the held and the admitted number.
struct Extent {
    name: &'static str,
    path: String,
    held: usize,
    most: usize,
    label: LocalizedCopy,
}

/// 📏️ The largest admitted number of every bounded quantity; lists shared by products count once per product that uses them, because each use is assessed.
pub const MOST_PRODUCTS: usize = 2_000;
pub const MOST_RECORDS: usize = 20_000;
pub const MOST_FIELDS: usize = 200_000;
pub const MOST_TITLES: usize = 10_000;
pub const MOST_LINKS: usize = 5_000;
pub const MOST_CURVE_REFERENCES: usize = 5_000;
pub const MOST_ATTRIBUTES: usize = 20_000;
pub const MOST_EXTENSION_FIELDS: usize = 10_000;
pub const MOST_GEOMETRIES: usize = 2_000;
pub const MOST_CONNECTIONS: usize = 40_000;
pub const MOST_CURVES: usize = 5_000;
pub const MOST_CURVE_POINTS: usize = 50_000;
pub const MOST_EDITION_CHOICES: usize = 1_000;
pub const MOST_STATED_ZEROS: usize = 500;
pub const LONGEST_ID: usize = 256;
pub const LONGEST_TEXT: usize = 8_192;
/// 🔢️ The largest amount of any number: far beyond every product figure and small enough that no product, power or unit conversion of a check overflows.
pub const LARGEST_NUMBER: f64 = 1e15;

fn attribute_count(attributes: &SheetAttributes) -> usize {
    if let SheetAttributes::Generic(held) = attributes { held.entries.len() } else { 0 }
}

fn attribute_texts(attributes: &SheetAttributes) -> Vec<&str> {
    match attributes {
        SheetAttributes::ValveHeating(a) => vec![&a.pressure_class, &a.connection_type],
        SheetAttributes::Radiator(a) => vec![&a.connection_type],
        SheetAttributes::PumpHeating(_) => Vec::new(),
        SheetAttributes::HeatGenerator(a) => vec![&a.fuel_type],
        SheetAttributes::Generic(a) => a.entries.iter().flat_map(|entry| [entry.key.as_str(), entry.value.as_str(), entry.unit.as_deref().unwrap_or("")]).collect(),
    }
}

fn longest<'a>(texts: impl Iterator<Item = &'a str>) -> usize {
    texts.map(str::len).max().unwrap_or(0)
}

fn bag_length(bag: &ExtensionBag) -> usize {
    longest(bag.fields.iter().flat_map(|(key, value)| [key.as_str(), value.as_str()]))
}

fn uses<'a>(product: &'a CatalogueProduct) -> impl Iterator<Item = &'a String> {
    let head = if let SheetAttributes::PumpHeating(a) = &product.configuration.attributes { a.qh_curve_ref.as_ref() } else { None };
    product.configuration.function_refs.iter().chain(head)
}

fn extents(document: &Vdi3805Snapshot) -> Vec<Extent> {
    let catalog = &document.catalog;
    let products = &catalog.products;
    let path_of = |index: usize, leaf: &str| format!("catalog.products[{index}].{leaf}");
    let total = |name, leaf: &str, most, label, count: &dyn Fn(&CatalogueProduct) -> usize| {
        let counts: Vec<usize> = products.iter().map(count).collect();
        let fullest = (0..counts.len()).max_by_key(|index| counts[*index]);
        Extent { name, path: fullest.map_or_else(|| "catalog.products".to_owned(), |index| path_of(index, leaf)), held: counts.iter().fold(0, |sum, count| sum.saturating_add(*count)), most, label }
    };
    let list = |name, path: &str, held, most, label| Extent { name, path: path.to_owned(), held, most, label };
    let widest = |name, whole: usize, leaf: &str, most, label, length: &dyn Fn(&CatalogueProduct) -> usize| {
        let lengths: Vec<usize> = products.iter().map(length).collect();
        match (0..lengths.len()).max_by_key(|index| lengths[*index]).filter(|index| lengths[*index] >= whole) {
            Some(index) => Extent { name, path: path_of(index, leaf), held: lengths[index], most, label },
            None => Extent { name, path: "catalog".to_owned(), held: whole, most, label },
        }
    };
    let rows = list("products", "catalog.products", products.len(), MOST_PRODUCTS, copy("products", "Produkte"));
    if rows.held > rows.most {
        return vec![rows];
    }
    let drawn = |product: &CatalogueProduct| product.configuration.geometry_ref.as_ref().and_then(|key| document.geometry.get(key)).map_or(0, |row| row.connections.len().saturating_add(row.parameters.len()));
    let points = |product: &CatalogueProduct| uses(product).filter_map(|key| document.curves.get(key)).fold(0usize, |sum, curve| sum.saturating_add(curve.points.len()));
    let fields = |product: &CatalogueProduct| product.records.iter().map(|record| record.fields.len()).sum();
    let extensions = |product: &CatalogueProduct| product.extensions.fields.len() + product.records.iter().map(|record| record.extensions.fields.len()).sum::<usize>();
    let ids = |product: &CatalogueProduct| {
        let identity = &product.identity;
        let own = [&product.id, &product.configuration.id, &identity.article_number, &identity.manufacturer_code, &identity.product_group];
        let links = product.accessories.iter().map(|link| &link.accessory_id).chain(product.components.iter().map(|link| &link.component_id));
        longest(own.into_iter().chain(links).chain(uses(product)).chain(&product.configuration.geometry_ref).map(String::as_str))
    };
    let texts = |product: &CatalogueProduct| {
        let held = product.title.iter().flat_map(|text| [&text.locale, &text.text]).chain(product.records.iter().flat_map(|record| record.fields.iter().chain([&record.family.0]))).map(String::as_str);
        longest(held.chain(attribute_texts(&product.configuration.attributes))).max(bag_length(&product.extensions)).max(product.records.iter().map(|record| bag_length(&record.extensions)).max().unwrap_or(0))
    };
    let file = &catalog.file;
    let map_ids = longest(document.geometry.iter().flat_map(|(key, row)| [key, &row.id].into_iter().chain(row.parameters.keys()).chain(row.connections.iter().flat_map(|held| [&held.id, &held.medium]))).chain(document.curves.iter().flat_map(|(key, row)| [key, &row.id, &row.x_unit.symbol, &row.y_unit.symbol])).chain(document.edition_profile.keys()).map(String::as_str));
    let file_texts = longest([&file.header_version, &file.manufacturer, &file.created, &file.charset].into_iter().map(String::as_str)).max(bag_length(&file.extensions)).max(bag_length(&catalog.extensions)).max(longest(document.stated().iter().flat_map(|held| [held.path.as_str(), held.reason.as_str()])));
    let shared_fields = file.extensions.fields.len() + catalog.extensions.fields.len();
    let mut extension_fields = total("extensionFields", "extensions", MOST_EXTENSION_FIELDS, copy("extension fields", "Erweiterungsfelder"), &extensions);
    extension_fields.held = extension_fields.held.saturating_add(shared_fields);
    if shared_fields > extension_fields.most {
        extension_fields.path = "catalog.extensions".to_owned();
    }
    let parts = document.geometry.values().fold(0usize, |sum, row| sum.saturating_add(row.connections.len()).saturating_add(row.parameters.len()));
    let mut connections = total("connections", "configuration.geometryRef", MOST_CONNECTIONS, copy("connections and parameters of the geometries, counted for each product", "Anschlüsse und Parameter der Geometrien, je Produkt gezählt"), &drawn);
    let mut curve_points = total("curvePoints", "configuration.functionRefs", MOST_CURVE_POINTS, copy("curve points, counted for each product", "Kennlinienpunkte, je Produkt gezählt"), &points);
    for (extent, held, path) in [(&mut connections, parts, "geometry"), (&mut curve_points, document.curves.values().fold(0usize, |sum, row| sum.saturating_add(row.points.len())), "curves")] {
        if held > extent.held {
            (extent.held, extent.path) = (held, path.to_owned());
        }
    }
    let [accessories, components] = products.iter().fold([0usize; 2], |sum, product| [sum[0].saturating_add(product.accessories.len()), sum[1].saturating_add(product.components.len())]);
    vec![
        rows,
        total("records", "records", MOST_RECORDS, copy("records", "Datensätze"), &|product| product.records.len()),
        total("fields", "records", MOST_FIELDS, copy("record fields", "Satzfelder"), &fields),
        total("titles", "title", MOST_TITLES, copy("titles", "Titel"), &|product| product.title.len()),
        total("links", if accessories >= components { "accessories" } else { "components" }, MOST_LINKS, copy("accessories and components", "Zubehörteile und Komponenten"), &|product| product.accessories.len().saturating_add(product.components.len())),
        total("curveReferences", "configuration.functionRefs", MOST_CURVE_REFERENCES, copy("curve references", "Kennlinienverweise"), &|product| product.configuration.function_refs.len()),
        total("attributes", "configuration.attributes", MOST_ATTRIBUTES, copy("sheet attributes", "Blattmerkmale"), &|product| attribute_count(&product.configuration.attributes)),
        extension_fields,
        list("geometries", "geometry", document.geometry.len(), MOST_GEOMETRIES, copy("geometries", "Geometrien")),
        connections,
        list("curves", "curves", document.curves.len(), MOST_CURVES, copy("characteristic curves", "Kennlinien")),
        curve_points,
        list("editionChoices", "editionProfile", document.edition_profile.len(), MOST_EDITION_CHOICES, copy("edition choices", "Ausgabenwahlen")),
        list("statedZeros", "statedZeros", document.stated().len(), MOST_STATED_ZEROS, copy("stated zeros", "bestätigte Nullen")),
        widest("idLength", map_ids, "id", LONGEST_ID, copy("bytes in the longest id", "Byte in der längsten ID"), &ids),
        widest("textLength", file_texts, "records", LONGEST_TEXT, copy("bytes in the longest text", "Byte im längsten Text"), &texts),
    ]
}

/// 🔢️ The first number of a document that is not a finite amount up to [`LARGEST_NUMBER`], with its field.
fn oversized(document: &Vdi3805Snapshot) -> Option<(String, f64)> {
    let seek = |numbers: &[(&str, f64)], row: &dyn Fn() -> String| numbers.iter().find(|(_, number)| !(number.abs() <= LARGEST_NUMBER)).map(|(leaf, number)| (format!("{}.{leaf}", row()), *number));
    let product = |(index, product): (usize, &CatalogueProduct)| {
        let numbers = match &product.configuration.attributes {
            SheetAttributes::ValveHeating(a) => vec![("kvsM3S", a.kvs_m3_s), ("authorityMin", a.authority_min), ("authorityMax", a.authority_max)],
            SheetAttributes::Radiator(a) => vec![("standardOutputW", a.standard_output_w), ("heatExponentN", a.heat_exponent_n), ("lengthM", a.length_m), ("heightM", a.height_m), ("depthM", a.depth_m)],
            SheetAttributes::PumpHeating(a) => vec![("nominalFlowM3S", a.nominal_flow_m3_s), ("nominalHeadM", a.nominal_head_m), ("motorPowerW", a.motor_power_w), ("hydraulicEfficiency", a.hydraulic_efficiency)],
            SheetAttributes::HeatGenerator(a) => vec![("nominalHeatOutputW", a.nominal_heat_output_w), ("flowTempMaxC", a.flow_temp_max_c), ("returnTempMinC", a.return_temp_min_c)],
            SheetAttributes::Generic(_) => Vec::new(),
        };
        seek(&numbers, &|| format!("catalog.products[{index}].configuration.attributes"))
    };
    let geometry = |(key, row): (&String, &ParametricGeometry)| {
        let b = &row.bbox;
        let port = |(index, held): (usize, &ConnectionPoint)| {
            let [x, y, z] = held.position;
            let [dx, dy, dz] = held.direction;
            seek(&[("position[0]", x), ("position[1]", y), ("position[2]", z), ("direction[0]", dx), ("direction[1]", dy), ("direction[2]", dz), ("diameterMm", held.diameter_mm.unwrap_or(0.0))], &|| format!("geometry[id={key}].connections[{index}]"))
        };
        seek(&[("minX", b.min_x), ("minY", b.min_y), ("minZ", b.min_z), ("maxX", b.max_x), ("maxY", b.max_y), ("maxZ", b.max_z)], &|| format!("geometry[id={key}].bbox"))
            .or_else(|| row.parameters.iter().find_map(|(name, number)| seek(&[(name, *number)], &|| format!("geometry[id={key}].parameters"))))
            .or_else(|| row.connections.iter().enumerate().find_map(port))
    };
    let curve = |(key, row): (&String, &CharacteristicCurve)| {
        let factors = seek(&[("xUnit.siFactor", row.x_unit.si_factor), ("yUnit.siFactor", row.y_unit.si_factor)], &|| format!("curves[id={key}]"));
        factors.or_else(|| row.points.iter().enumerate().find_map(|(index, point)| seek(&[("x", point.x), ("y", point.y)], &|| format!("curves[id={key}].points[{index}]"))))
    };
    document.catalog.products.iter().enumerate().find_map(product).or_else(|| document.geometry.iter().find_map(geometry)).or_else(|| document.curves.iter().find_map(curve))
}

fn beyond(name: &str, path: &str, held: f64, most: f64, label: LocalizedCopy, reason: LocalizedCopy, remedy: LocalizedCopy) -> CheckResult {
    let field = semio_s_artifact_norm_vdi3805_checks::names::field_name(path);
    CheckResult::assess(format!("vdi3805.1.modelRange.{name}"), part_label(1), clause("1", "scope"), SubjectRef::new("", path, label.clone()), copy("Range of our model", "Bereich unseres Modells"))
        .annex(ANNEX)
        .utilization(Quantity::new(QuantityKind::Dimensionless, held), Quantity::new(QuantityKind::Dimensionless, most))
        .status(CheckStatus::UnverifiedBasis)
        .explanation(copy(
            format!("Outside the range of our model: {} (field: {}). This bound is not from VDI 3805. No other check ran.", reason.en, field.en),
            format!("Außerhalb des Bereichs unseres Modells: {} (Feld: {}). Diese Grenze stammt nicht aus VDI 3805. Kein anderer Nachweis wurde geführt.", reason.de, field.de),
        ))
        .remedy(Remedy::advisory(SubjectRef::new("", path, label), remedy))
        .build()
}

/// 📏️ One open row for every quantity beyond the range of the model and one for the first number beyond it; empty for a document this program can assess.
pub fn check_model_range(document: &Vdi3805Snapshot) -> Vec<CheckResult> {
    let mut rows: Vec<CheckResult> = extents(document)
        .into_iter()
        .filter(|extent| extent.held > extent.most)
        .map(|Extent { name, path, held, most, label }| {
            let reason = copy(format!("{held} {}, at most {most} are assessed", label.en), format!("{held} {}, geprüft werden höchstens {most}", label.de));
            beyond(name, &path, held as f64, most as f64, label, reason, copy("Split the catalogue into smaller files.", "Katalog in kleinere Dateien aufteilen."))
        })
        .collect();
    if rows.is_empty() {
        rows.extend(oversized(document).map(|(path, number)| {
            let held = if number.is_finite() { number.abs() } else { f64::MAX };
            let reason = copy(format!("the number {number:e}, amounts up to {LARGEST_NUMBER:e} are assessed"), format!("die Zahl {}, geprüft werden Beträge bis {}", semio_s_plugin_norm_compliance::german_number(format_args!("{number:e}")), semio_s_plugin_norm_compliance::german_number(format_args!("{LARGEST_NUMBER:e}"))));
            beyond("number", &path, held, LARGEST_NUMBER, copy("number", "Zahl"), reason, copy("Enter the value in the unit of the field.", "Wert in der Einheit des Feldes eingeben."))
        }));
    }
    rows
}
