//! 🧮️ VDI 3805 projections of the handcrafted windows: pure functions of the manufacturer catalogue that fix what each window lists; the windows only draw them and the language-agnostic fixture states the numbers.

use semio_s_artifact_norm_vdi3805_model::{CatalogueProduct, CharacteristicCurve, Domain, SchemaStatus, SheetAttributes, SheetEntry, Vdi3805Snapshot, PART_37_DRAFT, SHEET_ENTRIES};
use semio_s_plugin_norm_app_surface::handcrafted_panels::number_text;
use semio_s_plugin_norm_compliance::{CheckReport, CheckStatus};
use semio_ui_locale::Locale;

/// 🌐️ The English or German word of a pair.
pub fn pick(locale: Locale, en: &'static str, de: &'static str) -> &'static str {
    if locale == Locale::De { de } else { en }
}

/// 🧭️ Whether `id` can stand inside a `[id=…]` path selector.
pub fn selector_safe(id: &str) -> bool {
    !id.is_empty() && !id.contains(['.', '[', ']', '='])
}

//#region 🔖️Sheets
/// 📄️ One sheet (Blatt) of the registry with what the catalogue holds for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SheetRow {
    pub id: u16,
    pub title: String,
    pub status: &'static str,
    pub domains: String,
    pub edition: Option<String>,
    pub related_draft: Option<String>,
    pub products: usize,
    pub first_product: Option<String>,
}

/// 🏷️ The lifecycle status of a sheet as a word.
pub fn status_term(status: SchemaStatus, locale: Locale) -> &'static str {
    match status {
        SchemaStatus::Published => pick(locale, "published", "veröffentlicht"),
        SchemaStatus::Checked => pick(locale, "checked", "geprüft"),
        SchemaStatus::Draft => pick(locale, "draft", "Entwurf"),
        SchemaStatus::Project => pick(locale, "project", "in Planung"),
        SchemaStatus::Withdrawn => pick(locale, "withdrawn", "zurückgezogen"),
        SchemaStatus::Superseded => pick(locale, "superseded", "ersetzt"),
        SchemaStatus::HistoricalProposal => pick(locale, "historical proposal", "historischer Vorschlag"),
        SchemaStatus::Reserved => pick(locale, "reserved", "reserviert"),
    }
}

/// 🏷️ The building-services domain of a sheet as a word.
pub fn domain_term(domain: Domain, locale: Locale) -> &'static str {
    match domain {
        Domain::Heating => pick(locale, "heating", "Heizung"),
        Domain::Ventilation => pick(locale, "ventilation", "Lüftung"),
        Domain::Sanitary => pick(locale, "sanitary", "Sanitär"),
        Domain::BuildingAutomation => pick(locale, "building automation", "Gebäudeautomation"),
        Domain::Electrical => pick(locale, "electrical", "Elektro"),
        Domain::Generic => pick(locale, "general", "allgemein"),
    }
}

/// 🏷️ The heading of a sheet: `Sheet 4 · Centrifugal pumps`, `Blatt 4 · Kreiselpumpen`, and `Part 1 · Fundamentals` for the basics.
pub fn sheet_title(entry: &SheetEntry, locale: Locale) -> String {
    let name = pick(locale, entry.title_en, entry.title_de);
    let id = entry.id.0;
    if id == 1 {
        format!("{} · {name}", pick(locale, "Part 1", "Teil 1"))
    } else if name.ends_with(&format!(" {id}")) {
        name.to_owned()
    } else {
        format!("{} {id} · {name}", pick(locale, "Sheet", "Blatt"))
    }
}

/// 📄️ Every sheet of the registry in order, Part 1 first, with the number of catalogue products and the first one to select.
pub fn sheet_rows(document: &Vdi3805Snapshot, locale: Locale) -> Vec<SheetRow> {
    SHEET_ENTRIES
        .iter()
        .map(|entry| {
            let held: Vec<&CatalogueProduct> = document.catalog.products.iter().filter(|product| product.sheet == entry.id).collect();
            SheetRow {
                id: entry.id.0,
                title: sheet_title(entry, locale),
                status: status_term(entry.status, locale),
                domains: entry.domains.iter().map(|domain| domain_term(*domain, locale)).collect::<Vec<_>>().join(", "),
                edition: entry.current_edition.map(|edition| format!("{}-{:02}", edition.year, edition.month)),
                related_draft: (entry.id == PART_37_DRAFT.id).then(|| {
                    let title = pick(locale, PART_37_DRAFT.title_en, PART_37_DRAFT.title_de);
                    PART_37_DRAFT.current_edition.map_or_else(|| title.to_owned(), |edition| {
                        format!("{}-{:02} · {title}", edition.year, edition.month)
                    })
                }),
                products: held.len(),
                first_product: held.first().map(|product| product.id.clone()),
            }
        })
        .collect()
}
//#endregion 🔖️Sheets

//#region 🔖️Focus
/// 🎯️ What the selection points at: the product every window shows and the sheet it belongs to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Focus {
    pub product: Option<String>,
    pub sheet: Option<u16>,
}

fn product_of(document: &Vdi3805Snapshot, id: &str) -> Option<String> {
    document.catalog.products.iter().find(|product| product.id == id)
        .or_else(|| document.catalog.products.iter().find(|product| product.configuration.geometry_ref.as_deref() == Some(id)))
        .or_else(|| document.catalog.products.iter().find(|product| curve_ids(document, product).iter().any(|curve| curve.as_str() == id)))
        .map(|product| product.id.clone())
}

/// 🎯️ The focus of the selected entity ids: the first product, geometry or curve they name; with no usable selection the first product of the catalogue.
pub fn focus(document: &Vdi3805Snapshot, selected: &[String]) -> Focus {
    let product = selected.iter().find_map(|id| product_of(document, id)).or_else(|| document.catalog.products.first().map(|product| product.id.clone()));
    let sheet = product.as_deref().and_then(|id| document.catalog.products.iter().find(|product| product.id == id)).map(|product| product.sheet.0);
    Focus { product, sheet }
}

/// 📦️ The product of an id.
pub fn product<'a>(document: &'a Vdi3805Snapshot, id: &str) -> Option<&'a CatalogueProduct> {
    document.catalog.products.iter().find(|product| product.id == id)
}

/// 🚦️ The worst check status of a product: failures before warnings before unverified bases before passes; `None` while no check concerns it.
pub fn worst_status(report: &CheckReport, product_id: &str) -> Option<CheckStatus> {
    let rank = |status: CheckStatus| match status {
        CheckStatus::Fail => 5,
        CheckStatus::Warning => 4,
        CheckStatus::UnverifiedBasis => 3,
        CheckStatus::Pass => 2,
        CheckStatus::Info => 1,
        CheckStatus::NotApplicable => 0,
    };
    report.checks.iter().filter(|check| check.subject.entity_id == product_id).map(|check| check.status).max_by_key(|status| rank(*status))
}
//#endregion 🔖️Focus

//#region 🔖️Families
/// 👪️ A product family: the products of one sheet that one product group of the manufacturer offers, each of them a variant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Family {
    pub sheet: u16,
    pub group: String,
    pub members: Vec<String>,
}

/// 👪️ The product families of the catalogue in document order.
pub fn families(document: &Vdi3805Snapshot) -> Vec<Family> {
    let mut out: Vec<Family> = Vec::new();
    for product in &document.catalog.products {
        let group = &product.identity.product_group;
        match out.iter_mut().find(|family| family.sheet == product.sheet.0 && family.group == *group) {
            Some(family) => family.members.push(product.id.clone()),
            None => out.push(Family { sheet: product.sheet.0, group: group.clone(), members: vec![product.id.clone()] }),
        }
    }
    out
}

/// 👪️ The family a product belongs to.
pub fn family_of(document: &Vdi3805Snapshot, product_id: &str) -> Option<Family> {
    families(document).into_iter().find(|family| family.members.iter().any(|member| member == product_id))
}
//#endregion 🔖️Families

//#region 🔖️Attributes
/// 🔢️ The stored value of one attribute of a sheet.
#[derive(Clone, Debug, PartialEq)]
pub enum Raw {
    Number(f64),
    Text(String),
}

/// 🧾️ One attribute (Blattmerkmal) of a variant: the key of its value path, its bilingual name, the unit it is stored in and the unit and factor it is shown in.
#[derive(Clone, Debug, PartialEq)]
pub struct Cell {
    pub key: String,
    pub en: String,
    pub de: String,
    pub unit: &'static str,
    pub shown_unit: &'static str,
    pub scale: f64,
    pub raw: Raw,
}

impl Cell {
    fn number(key: &str, en: &str, de: &str, unit: &'static str, value: f64) -> Self {
        Self { key: key.to_owned(), en: en.to_owned(), de: de.to_owned(), unit, shown_unit: unit, scale: 1.0, raw: Raw::Number(value) }
    }

    fn shown_in(self, shown_unit: &'static str, scale: f64) -> Self {
        Self { shown_unit, scale, ..self }
    }

    fn text(key: &str, en: &str, de: &str, value: &str) -> Self {
        Self { key: key.to_owned(), en: en.to_owned(), de: de.to_owned(), unit: "", shown_unit: "", scale: 1.0, raw: Raw::Text(value.to_owned()) }
    }

    /// 🏷️ The name of the attribute.
    pub fn name(&self, locale: Locale) -> &str {
        if locale == Locale::De { &self.de } else { &self.en }
    }

    /// 🏷️ The name with the unit the value is shown in, `kvs [m³/h]`.
    pub fn shown_label(&self, locale: Locale) -> String {
        if self.shown_unit.is_empty() { self.name(locale).to_owned() } else { format!("{} [{}]", self.name(locale), self.shown_unit) }
    }

    /// 🏷️ The name with the unit the value is stored in, the unit an input row writes: `kvs [m³/s]`.
    pub fn stored_label(&self, locale: Locale) -> String {
        if self.unit.is_empty() { self.name(locale).to_owned() } else { format!("{} [{}]", self.name(locale), self.unit) }
    }

    /// 🔢️ The value as shown, in the decimal notation of `locale`.
    pub fn shown(&self, locale: Locale) -> String {
        match &self.raw {
            Raw::Number(value) => number_text(value * self.scale, locale),
            Raw::Text(text) if text.is_empty() => "–".to_owned(),
            Raw::Text(text) => text.clone(),
        }
    }
}

const M3_S_TO_M3_H: f64 = 3600.0;

/// 🧾️ The attributes of a sheet in the order the sheet lists them; stored keys are the camelCase names of the value tree.
pub fn attribute_cells(attributes: &SheetAttributes) -> Vec<Cell> {
    match attributes {
        SheetAttributes::ValveHeating(a) => vec![
            Cell::number("dn", "DN", "DN", "", f64::from(a.dn)),
            Cell::number("kvsM3S", "kvs", "kvs", "m³/s", a.kvs_m3_s).shown_in("m³/h", M3_S_TO_M3_H),
            Cell::text("pressureClass", "Pressure class", "Druckstufe", &a.pressure_class),
            Cell::text("connectionType", "Connection", "Anschlussart", &a.connection_type),
            Cell::number("authorityMin", "Authority min.", "Ventilautorität min.", "", a.authority_min),
            Cell::number("authorityMax", "Authority max.", "Ventilautorität max.", "", a.authority_max),
        ],
        SheetAttributes::Radiator(a) => vec![
            Cell::number("standardOutputW", "Standard output Φ_N", "Normwärmeleistung Φ_N", "W", a.standard_output_w),
            Cell::number("heatExponentN", "Exponent n", "Exponent n", "", a.heat_exponent_n),
            Cell::number("lengthM", "Length", "Länge", "m", a.length_m),
            Cell::number("heightM", "Height", "Höhe", "m", a.height_m),
            Cell::number("depthM", "Depth", "Tiefe", "m", a.depth_m),
            Cell::text("connectionType", "Connection", "Anschlussart", &a.connection_type),
        ],
        SheetAttributes::PumpHeating(a) => vec![
            Cell::number("dnSuction", "DN suction", "DN Saugseite", "", f64::from(a.dn_suction)),
            Cell::number("dnDischarge", "DN discharge", "DN Druckseite", "", f64::from(a.dn_discharge)),
            Cell::number("nominalFlowM3S", "Nominal flow", "Nennvolumenstrom", "m³/s", a.nominal_flow_m3_s).shown_in("m³/h", M3_S_TO_M3_H),
            Cell::number("nominalHeadM", "Nominal head", "Nennförderhöhe", "m", a.nominal_head_m),
            Cell::number("motorPowerW", "Motor power", "Motorleistung", "W", a.motor_power_w),
            Cell::number("hydraulicEfficiency", "Hydraulic efficiency", "Hydraulischer Wirkungsgrad", "", a.hydraulic_efficiency),
        ],
        SheetAttributes::HeatGenerator(a) => vec![
            Cell::number("nominalHeatOutputW", "Nominal heat output", "Nennwärmeleistung", "W", a.nominal_heat_output_w),
            Cell::text("fuelType", "Fuel", "Brennstoff", &a.fuel_type),
            Cell::number("flowTempMaxC", "Max. flow temperature", "Max. Vorlauftemperatur", "°C", a.flow_temp_max_c),
            Cell::number("returnTempMinC", "Min. return temperature", "Min. Rücklauftemperatur", "°C", a.return_temp_min_c),
        ],
        SheetAttributes::Generic(a) => a.entries.iter().enumerate().map(|(index, entry)| Cell::text(&format!("entries[{index}].value"), &entry.key, &entry.key, &entry.value)).collect(),
    }
}

/// 🧾️ The attributes of a variant.
pub fn product_cells(product: &CatalogueProduct) -> Vec<Cell> {
    attribute_cells(&product.configuration.attributes)
}

/// 🛤️ The value path of attribute `key` of a variant, the path the `setField` command of an input row writes.
pub fn attribute_path(product_id: &str, key: &str) -> String {
    format!("catalog.products[id={product_id}].configuration.attributes.{key}")
}
//#endregion 🔖️Attributes

//#region 🔖️Performance
/// 🔗️ The characteristic curves of a product that the document holds.
pub fn curve_ids(document: &Vdi3805Snapshot, product: &CatalogueProduct) -> Vec<String> {
    semio_s_artifact_norm_vdi3805_scene::diagrams::curve_ids(document, product)
}

/// 📈️ The characteristic curves of a product.
pub fn curves_of<'a>(document: &'a Vdi3805Snapshot, product: &CatalogueProduct) -> Vec<&'a CharacteristicCurve> {
    curve_ids(document, product).iter().filter_map(|id| document.curves.get(id)).collect()
}

fn range_text(values: impl Iterator<Item = f64> + Clone, unit: &str, locale: Locale) -> String {
    let low = values.clone().fold(f64::INFINITY, f64::min);
    let high = values.fold(f64::NEG_INFINITY, f64::max);
    let unit = if unit.is_empty() { String::new() } else { format!(" {unit}") };
    format!("{} … {}{unit}", number_text(low, locale), number_text(high, locale))
}

/// 📈️ The text alternative of one characteristic curve: its points and the ranges of both axes.
pub fn curve_summary(curve: &CharacteristicCurve, locale: Locale) -> String {
    if curve.points.is_empty() {
        return format!("{}: {}", curve.id, pick(locale, "no points", "keine Punkte"));
    }
    let xs = range_text(curve.points.iter().map(|point| point.x), &curve.x_unit.symbol, locale);
    let ys = range_text(curve.points.iter().map(|point| point.y), &curve.y_unit.symbol, locale);
    format!("{}: {} {}, {} {xs}, {} {ys}", curve.id, curve.points.len(), pick(locale, "points", "Punkte"), pick(locale, "argument", "Argument"), pick(locale, "value", "Wert"))
}

/// 📈️ The text alternative of the performance of a product: the nominal operating point of a pump, the standard output of a radiator, the kvs value of a valve, the heat output of a generator, then one line per characteristic curve.
pub fn performance_lines(document: &Vdi3805Snapshot, product: &CatalogueProduct, locale: Locale) -> Vec<String> {
    let mut lines = Vec::new();
    match &product.configuration.attributes {
        SheetAttributes::PumpHeating(a) => lines.push(format!("{}: {} m³/h, {} m", pick(locale, "Nominal operating point", "Nennbetriebspunkt"), number_text(a.nominal_flow_m3_s * M3_S_TO_M3_H, locale), number_text(a.nominal_head_m, locale))),
        SheetAttributes::Radiator(a) => lines.push(format!("{}: {} W, n = {}", pick(locale, "Standard output at 75/65/20 °C", "Normleistung bei 75/65/20 °C"), number_text(a.standard_output_w, locale), number_text(a.heat_exponent_n, locale))),
        SheetAttributes::ValveHeating(a) => lines.push(format!("kvs: {} m³/h", number_text(a.kvs_m3_h(), locale))),
        SheetAttributes::HeatGenerator(a) => lines.push(format!("{}: {} W", pick(locale, "Nominal heat output", "Nennwärmeleistung"), number_text(a.nominal_heat_output_w, locale))),
        SheetAttributes::Generic(_) => {}
    }
    lines.extend(curves_of(document, product).into_iter().map(|curve| curve_summary(curve, locale)));
    lines
}
//#endregion 🔖️Performance
