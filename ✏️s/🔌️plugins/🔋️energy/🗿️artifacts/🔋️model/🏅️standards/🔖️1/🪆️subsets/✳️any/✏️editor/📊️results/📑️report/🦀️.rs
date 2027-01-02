//! 📑️ The result tables, charts and exports of one run, in English or German: every figure the results
//! window shows, the CSV files and the readable report come from the builders here.

#[path = "💱️cost-basis/🦀️.rs"]
pub mod cost_basis;

use crate::economics::{TouPeriod, UtilityTariff};
use crate::kernel::coverage::coverage_text;
use crate::meters::{EndUse, FuelType};
use crate::output::push_csv_record;
use crate::results::ledger::{date_of, Carrier, FactorKind, FactorSource, Factors, Flow, FACTOR_CARRIERS, LedgerFigures, LedgerSource, Load, Peak, Period, Quantity, ZoneFigures};
use semio_plugin_window_kits::chart_kit::{ChartKind, ChartSeries, ChartView};
use semio_ui_locale::Locale;

const CHART_WIDTH: f64 = 760.0;
const CHART_HEIGHT: f64 = 340.0;
const MONTHS: [[&str; 12]; 2] = [["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"], ["Jan", "Feb", "Mär", "Apr", "Mai", "Jun", "Jul", "Aug", "Sep", "Okt", "Nov", "Dez"]];

/// 🗣️ Picks one of the two authored languages; neither is a default.
pub fn say(locale: Locale, en: &'static str, de: &'static str) -> &'static str {
    match locale {
        Locale::En => en,
        Locale::De => de,
    }
}

/// 🔢️ A figure with `decimals` places, decimal comma in German.
pub fn number(value: f64, decimals: usize, locale: Locale) -> String {
    if !value.is_finite() {
        return "–".to_string();
    }
    let text = format!("{value:.decimals$}");
    let text = if text.trim_start_matches(['-', '0', '.']).is_empty() { text.trim_start_matches('-').to_string() } else { text };
    match locale {
        Locale::En => text,
        Locale::De => text.replace('.', ","),
    }
}

/// ✏️ A stored value as an input or cell shows it: every digit, decimal comma in German.
pub fn entry(value: f64, locale: Locale) -> String {
    match locale {
        Locale::En => value.to_string(),
        Locale::De => value.to_string().replace('.', ","),
    }
}

pub fn month_name(month: u8, locale: Locale) -> &'static str {
    MONTHS[usize::from(locale == Locale::De)][usize::from(month.clamp(1, 12) - 1)]
}

/// 🕐️ Calendar date and hour ending of a run hour.
pub fn time_label(figures: &LedgerFigures, hour: u32, locale: Locale) -> String {
    let (_, month, day) = date_of(figures.start, hour);
    format!("{day} {} {:02}:00", month_name(month, locale), hour % 24 + 1)
}

pub fn carrier_label(carrier: Carrier, locale: Locale) -> &'static str {
    match carrier {
        Carrier::Electricity => say(locale, "Electricity", "Strom"),
        Carrier::NaturalGas => say(locale, "Natural gas", "Erdgas"),
        Carrier::DistrictHeating => say(locale, "District heating", "Fernwärme"),
        Carrier::DistrictCooling => say(locale, "District cooling", "Fernkälte"),
        Carrier::OtherFuel => say(locale, "Other fuel", "Sonstiger Brennstoff"),
        Carrier::IdealHeating => say(locale, "Ideal-loads heating", "Ideale Heizlast"),
        Carrier::IdealCooling => say(locale, "Ideal-loads cooling", "Ideale Kühllast"),
        Carrier::OnSiteGeneration => say(locale, "On-site generation", "Eigenerzeugung"),
    }
}

pub fn end_use_label(end_use: EndUse, locale: Locale) -> &'static str {
    match end_use {
        EndUse::Heating => say(locale, "Heating", "Heizen"),
        EndUse::Cooling => say(locale, "Cooling", "Kühlen"),
        EndUse::InteriorLighting => say(locale, "Interior lighting", "Innenbeleuchtung"),
        EndUse::ExteriorLighting => say(locale, "Exterior lighting", "Außenbeleuchtung"),
        EndUse::InteriorEquipment => say(locale, "Interior equipment", "Geräte innen"),
        EndUse::ExteriorEquipment => say(locale, "Exterior equipment", "Geräte außen"),
        EndUse::Fans => say(locale, "Fans", "Ventilatoren"),
        EndUse::Pumps => say(locale, "Pumps", "Pumpen"),
        EndUse::HeatRejection => say(locale, "Heat rejection", "Rückkühlung"),
        EndUse::Humidification => say(locale, "Humidification", "Befeuchtung"),
        EndUse::Dehumidification => say(locale, "Dehumidification", "Entfeuchtung"),
        EndUse::WaterSystems => say(locale, "Hot water", "Warmwasser"),
        EndUse::Refrigeration => say(locale, "Refrigeration", "Kälte für Kühlgüter"),
        EndUse::Generators => say(locale, "Generators", "Erzeuger"),
        EndUse::Custom(_) => say(locale, "Other", "Sonstiges"),
    }
}

/// 💰️ Assumptions and the presence bits of prices the user entered.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Assumptions {
    pub currency: String,
    pub electricity_per_kwh: f64,
    pub electricity_per_kw_month: f64,
    pub electricity_per_month: f64,
    /// 💶️ What the grid pays per exported kWh; presence is recorded separately.
    pub electricity_export_per_kwh: f64,
    pub natural_gas_per_kwh: f64,
    pub district_heating_per_kwh: f64,
    pub district_cooling_per_kwh: f64,
    pub other_fuel_per_kwh: f64,
    /// 🏷️ Authored rate slots in electricity energy, demand, fixed, export, gas, heat, cooling and other order.
    pub price_presence: u32,
    /// 🌿️ The primary energy and emission factors the user set; none is assumed.
    pub factors: Factors,
}

/// 💰️ The run's bill per priced, purchased carrier. Electricity is billed on the grid import, not on the
/// building's consumption. Ideal loads are loads, not purchases, and are never priced.
pub fn costs<S: LedgerSource>(figures: &LedgerFigures, source: &S, assumptions: &Assumptions) -> Vec<(Carrier, f64)> {
    let rate = |index: u32, value: f64| if assumptions.price_presence & (1 << index) != 0 { value } else { 0.0 };
    [
        (Carrier::Electricity, FuelType::Electricity, rate(0, assumptions.electricity_per_kwh), rate(1, assumptions.electricity_per_kw_month), rate(2, assumptions.electricity_per_month), 0b0000_0111),
        (Carrier::NaturalGas, FuelType::NaturalGas, rate(4, assumptions.natural_gas_per_kwh), 0.0, 0.0, 0b0001_0000),
        (Carrier::DistrictHeating, FuelType::DistrictHeating, rate(5, assumptions.district_heating_per_kwh), 0.0, 0.0, 0b0010_0000),
        (Carrier::DistrictCooling, FuelType::DistrictCooling, rate(6, assumptions.district_cooling_per_kwh), 0.0, 0.0, 0b0100_0000),
        (Carrier::OtherFuel, FuelType::FuelOil, rate(7, assumptions.other_fuel_per_kwh), 0.0, 0.0, 0b1000_0000),
    ].into_iter().filter(|(_, _, _, _, _, bits)| assumptions.price_presence & *bits != 0).map(|(carrier, fuel, energy, demand, fixed, _)| {
        let period = TouPeriod { name: String::new(), start_hour: 0, end_hour: 0, months: Vec::new(), energy_rate_per_kwh: energy, demand_rate_per_kw: demand };
        let tariff = UtilityTariff { name: String::new(), fuel, periods: vec![period], fixed_monthly_charge: fixed, ratchet_percent: 0.0 };
        let hours = if carrier == Carrier::Electricity { figures.flow_hours(source, Flow::Import) } else { figures.carrier_hours(source, carrier) };
        let bill = tariff.bill(hours.iter().enumerate().map(|(hour, watts)| (date_of(figures.start, hour as u32).1, (hour % 24) as u8, watts / 1000.0)));
        (carrier, bill.total())
    }).collect()
}

/// 💶️ What the exported electricity earns, `None` unless an export price was entered.
pub fn export_revenue(figures: &LedgerFigures, assumptions: &Assumptions) -> Option<f64> {
    (assumptions.price_presence & (1 << 3) != 0).then(|| figures.flow(Flow::Export).annual_kwh() * assumptions.electricity_export_per_kwh)
}

/// 🏷️ A carrier's name where it states what the building consumed.
pub fn consumption_label(carrier: Carrier, locale: Locale) -> String {
    format!("{}: {}", say(locale, "Consumption", "Verbrauch"), carrier_label(carrier, locale))
}

pub fn flow_label(flow: Flow, locale: Locale) -> &'static str {
    match flow {
        Flow::Import => say(locale, "Grid import", "Netzbezug"),
        Flow::Export => say(locale, "Grid export", "Netzeinspeisung"),
        Flow::Charge => say(locale, "Battery charge", "Batterieladung"),
        Flow::Discharge => say(locale, "Battery discharge", "Batterieentladung"),
        Flow::StorageLoss => say(locale, "Storage losses", "Speicherverluste"),
        Flow::StoredChange => say(locale, "Change in stored energy", "Änderung der gespeicherten Energie"),
    }
}

pub fn weighted_label(kind: FactorKind, locale: Locale) -> &'static str {
    match kind {
        FactorKind::PrimaryEnergy => say(locale, "Primary energy [kWh]", "Primärenergie [kWh]"),
        FactorKind::Emission => say(locale, "Greenhouse gas emissions [kg CO2e]", "Treibhausgasemissionen [kg CO2e]"),
    }
}

/// ⚖️ From the unit of the weighted sum to the unit shown: emissions add up in g and are shown in kg.
fn weighted_scale(kind: FactorKind) -> f64 {
    match kind {
        FactorKind::PrimaryEnergy => 1.0,
        FactorKind::Emission => 0.001,
    }
}

pub fn source_label(source: FactorSource, locale: Locale) -> &'static str {
    match source {
        FactorSource::Entered => say(locale, "own value", "eigener Wert"),
        FactorSource::GmodgAnnex4 => say(locale, "GModG annex 4", "GModG Anlage 4"),
        FactorSource::GmodgAnnex9 => say(locale, "GModG annex 9", "GModG Anlage 9"),
        FactorSource::EnergyPlus => "EnergyPlus 25.2.0",
    }
}

/// 📚️ The text a preset's factors were read from: title, version, place and date.
pub fn source_reference(source: FactorSource, locale: Locale) -> &'static str {
    match source {
        FactorSource::Entered => say(locale, "Entered by the user.", "Von der Nutzerin oder dem Nutzer eingegeben."),
        FactorSource::GmodgAnnex4 => say(locale, "Gebäudemodernisierungsgesetz (GModG, formerly GEG), annex 4 (to § 22(1)), rows 2 and 9, non-renewable primary energy; BGBl. I 2020, 1775; law as last amended 23 July 2026 (BGBl. 2026 I No. 226); gesetze-im-internet.de, read 23 December 2026.", "Gebäudemodernisierungsgesetz (GModG, vormals GEG), Anlage 4 (zu § 22 Absatz 1), Nummern 2 und 9, nicht erneuerbarer Anteil; BGBl. I 2020, 1775; Gesetz zuletzt geändert am 23.07.2026 (BGBl. 2026 I Nr. 226); gesetze-im-internet.de, gelesen am 23.12.2026."),
        FactorSource::GmodgAnnex9 => say(locale, "Gebäudemodernisierungsgesetz (GModG, formerly GEG), annex 9 (to § 85(6)), number 3, rows 2 and 12; BGBl. I 2020, 1788-1789; law as last amended 23 July 2026 (BGBl. 2026 I No. 226); gesetze-im-internet.de, read 23 December 2026.", "Gebäudemodernisierungsgesetz (GModG, vormals GEG), Anlage 9 (zu § 85 Absatz 6), Nummer 3, Zeilen 2 und 12; BGBl. I 2020, 1788-1789; Gesetz zuletzt geändert am 23.07.2026 (BGBl. 2026 I Nr. 226); gesetze-im-internet.de, gelesen am 23.12.2026."),
        FactorSource::EnergyPlus => say(locale, "EnergyPlus 25.2.0 default source energy factors, src/EnergyPlus/OutputReportTabular.cc, lines 2814-2827 and 8367-8370; district heating water = 1.084 / 0.3, district cooling = 3.167 / 3.0.", "Standard-Primärenergiefaktoren von EnergyPlus 25.2.0, src/EnergyPlus/OutputReportTabular.cc, Zeilen 2814-2827 und 8367-8370; Fernwärme (Wasser) = 1,084 / 0,3, Fernkälte = 3,167 / 3,0."),
    }
}

/// 🏷️ The distinct sources behind the factors that enter one weighted figure.
fn used_sources(figures: &LedgerFigures, factors: &Factors, kind: FactorKind, locale: Locale) -> String {
    let mut sources: Vec<&str> = Vec::new();
    for carrier in FACTOR_CARRIERS.into_iter().filter(|carrier| figures.supplied_kwh(*carrier) != 0.0) {
        if let Some(factor) = factors.get(kind, carrier) {
            let label = source_label(factor.source, locale);
            if !sources.contains(&label) {
                sources.push(label);
            }
        }
    }
    sources.join(", ")
}

/// 📐️ The quantity a weighted total of this kind is stated in.
fn weighted_dimension(kind: FactorKind) -> Dimension {
    if kind == FactorKind::Emission {
        Dimension::Emissions
    } else {
        Dimension::Energy
    }
}

/// 🌿️ Primary energy and emissions per supplied carrier, with every factor and where it comes from.
/// Electricity counts as supplied by the grid import.
pub fn environment_table(figures: &LedgerFigures, assumptions: &Assumptions, measure: Measure) -> Table {
    let locale = measure.locale;
    let columns = [
        say(locale, "Carrier", "Energieträger"),
        &measure.heading(say(locale, "Supplied", "Bezug"), Dimension::Energy),
        say(locale, "Primary energy factor [kWh/kWh]", "Primärenergiefaktor [kWh/kWh]"),
        say(locale, "Source of the factor", "Quelle des Faktors"),
        &measure.heading(say(locale, "Primary energy", "Primärenergie"), Dimension::Energy),
        &measure.heading(say(locale, "Emission factor", "Emissionsfaktor"), Dimension::EmissionFactor),
        say(locale, "Source of the factor", "Quelle des Faktors"),
        &measure.heading(say(locale, "Emissions", "Emissionen"), Dimension::Emissions),
    ];
    let mut out = table(say(locale, "Primary energy and emissions", "Primärenergie und Emissionen"), columns.map(str::to_string).to_vec());
    let not_set = say(locale, "not set", "nicht gesetzt");
    for carrier in FACTOR_CARRIERS {
        let supplied = figures.supplied_kwh(carrier);
        if supplied == 0.0 && FactorKind::ALL.iter().all(|kind| assumptions.factors.get(*kind, carrier).is_none()) {
            continue;
        }
        let name = if carrier == Carrier::Electricity { flow_label(Flow::Import, locale) } else { carrier_label(carrier, locale) };
        let mut row = vec![name.to_string(), measure.number(Some(Dimension::Energy), supplied, 1)];
        for kind in FactorKind::ALL {
            match assumptions.factors.get(kind, carrier) {
                Some(factor) => row.extend([measure.number((kind == FactorKind::Emission).then_some(Dimension::EmissionFactor), factor.value, if kind == FactorKind::PrimaryEnergy { 3 } else { 0 }), source_label(factor.source, locale).to_string(), measure.number(Some(weighted_dimension(kind)), supplied * factor.value * weighted_scale(kind), 1)]),
                None => row.extend([not_set.to_string(), "–".into(), "–".into()]),
            }
        }
        out.rows.push(row);
    }
    let mut total = vec![say(locale, "Total", "Summe").to_string(), "–".into()];
    for kind in FactorKind::ALL {
        let value = figures.weighted(&assumptions.factors, kind).map_or_else(|_| "–".to_string(), |value| measure.number(Some(weighted_dimension(kind)), value * weighted_scale(kind), 1));
        total.extend(["–".to_string(), "–".into(), value]);
    }
    out.rows.push(total);
    out
}

/// 📚️ The full reference of every preset a factor was taken from.
pub fn factor_sources_table(factors: &Factors, locale: Locale) -> Table {
    let mut out = table(say(locale, "Sources of the factors", "Quellen der Faktoren"), vec![say(locale, "Source", "Quelle").into(), say(locale, "Reference", "Fundstelle").into()]);
    for source in FactorSource::PRESETS {
        if FactorKind::ALL.iter().any(|kind| FACTOR_CARRIERS.iter().any(|carrier| factors.get(*kind, *carrier).is_some_and(|factor| factor.source == source))) {
            out.rows.push(vec![source_label(source, locale).into(), source_reference(source, locale).into()]);
        }
    }
    out
}

/// 📋️ One table of figures; the first column names the row.
#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    pub title: String,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

fn table(title: &str, columns: Vec<String>) -> Table {
    Table { title: title.to_string(), columns, rows: Vec::new() }
}

fn approximate(figures: &LedgerFigures, end_use: EndUse, locale: Locale) -> &'static str {
    if figures.is_approximate(end_use) {
        say(locale, " (approximate)", " (Näherung)")
    } else {
        ""
    }
}

/// 📊️ The annual figures: consumption by fuel, ideal loads apart from fuels, end uses, site and
/// source totals with their intensities and, where prices were entered, cost.
pub fn summary_table<S: LedgerSource>(figures: &LedgerFigures, source: &S, assumptions: &Assumptions, measure: Measure) -> Table {
    let locale = measure.locale;
    let area = figures.floor_area_m2();
    let mut out = table(say(locale, "Annual energy summary", "Jahresenergie-Übersicht"), vec![say(locale, "Item", "Position").into(), say(locale, "Value [kWh unless stated]", "Wert [kWh, sofern nicht anders angegeben]").replace("kWh", measure.system.symbol(Dimension::Energy)), say(locale, "Per floor area [per m²]", "Je Fläche [je m²]").replace("m²", measure.system.symbol(Dimension::Area))]);
    let mut row = |name: String, kwh: f64| out.rows.push(vec![name, measure.number(Some(Dimension::Energy), kwh, 0), measure.intensity(kwh, area).map_or_else(|| "–".into(), |intensity| number(intensity, 1, locale))]);
    for (end_use, kwh) in figures.end_uses_kwh() {
        row(format!("{}{}", end_use_label(end_use, locale), approximate(figures, end_use, locale)), kwh);
    }
    for (carrier, kwh) in figures.fuels_kwh() {
        row(consumption_label(carrier, locale), kwh);
    }
    for carrier in [Carrier::IdealHeating, Carrier::IdealCooling] {
        let kwh = figures.carrier(carrier).annual_kwh();
        if kwh != 0.0 {
            row(format!("{} ({})", carrier_label(carrier, locale), say(locale, "load, not a fuel", "Last, kein Brennstoff")), kwh);
        }
    }
    row(say(locale, "Energy consumption", "Energieverbrauch").into(), figures.consumed_energy_kwh());
    row(say(locale, "Site energy consumption incl. ideal loads (EUI basis)", "Endenergieverbrauch inkl. idealer Lasten (Basis der Energiekennzahl)").into(), figures.site_energy_kwh());
    for kind in FactorKind::ALL {
        let name = measure.relabel(weighted_label(kind, locale), Some(weighted_dimension(kind)));
        out.rows.push(match figures.weighted(&assumptions.factors, kind) {
            Ok(total) => {
                let total = total * weighted_scale(kind);
                let intensity = (area > 0.0).then(|| measure.value(Some(weighted_dimension(kind)), total) / measure.system.convert(Dimension::Area, area));
                vec![format!("{name} ({}: {})", say(locale, "factors", "Faktoren"), used_sources(figures, &assumptions.factors, kind, locale)), measure.number(Some(weighted_dimension(kind)), total, 0), intensity.map_or_else(|| "–".into(), |intensity| number(intensity, 1, locale))]
            }
            Err(missing) => vec![format!("{name} ({}: {})", say(locale, "not shown, factor not set for", "nicht angezeigt, Faktor fehlt für"), missing.into_iter().map(|carrier| carrier_label(carrier, locale)).collect::<Vec<_>>().join(", ")), "–".into(), "–".into()],
        });
    }
    let area_row = vec![measure.heading(say(locale, "Floor area", "Bezugsfläche"), Dimension::Area), measure.number(Some(Dimension::Area), area, 1), "–".into()];
    out.rows.push(area_row);
    let billed = costs(figures, source, assumptions).into_iter().map(|(carrier, cost)| {
        let name = if carrier == Carrier::Electricity { flow_label(Flow::Import, locale) } else { carrier_label(carrier, locale) };
        (format!("{}: {name}", say(locale, "Cost", "Kosten")), cost)
    });
    let earned = export_revenue(figures, assumptions).map(|revenue| (format!("{}: {}", say(locale, "Revenue", "Erlös"), flow_label(Flow::Export, locale)), revenue));
    for (name, amount) in billed.chain(earned) {
        out.rows.push(vec![format!("{name} [{}]", assumptions.currency), number(amount, 2, locale), measure.per_area(amount, area).map_or_else(|| "–".into(), |each| number(each, 2, locale))]);
    }
    out
}

/// 🔌️ The electricity section: what the building consumed, what was generated on site, what crossed the grid
/// connection and what the batteries did. Import = consumption - generation + export + storage losses +
/// change in stored energy.
pub fn electricity_table(figures: &LedgerFigures, locale: Locale) -> Table {
    let mut out = table(say(locale, "Annual electricity balance", "Jahresbilanz Strom"), vec![say(locale, "Item", "Position").into(), say(locale, "Energy [kWh]", "Energie [kWh]").into()]);
    out.rows.push(vec![say(locale, "Electricity consumption of the building", "Stromverbrauch des Gebäudes").into(), number(figures.carrier(Carrier::Electricity).annual_kwh(), 1, locale)]);
    out.rows.push(vec![say(locale, "On-site generation", "Eigenerzeugung").into(), number(figures.generation_kwh(), 1, locale)]);
    for flow in Flow::ALL {
        out.rows.push(vec![flow_label(flow, locale).into(), number(figures.flow(flow).annual_kwh(), 1, locale)]);
    }
    out
}

/// 📅️ The electricity balance per month.
pub fn electricity_monthly_table(figures: &LedgerFigures, locale: Locale) -> Table {
    let mut columns = vec![say(locale, "Month", "Monat").to_string(), say(locale, "Consumption [kWh]", "Verbrauch [kWh]").into(), say(locale, "On-site generation [kWh]", "Eigenerzeugung [kWh]").into()];
    columns.extend(Flow::ALL.map(|flow| format!("{} [kWh]", flow_label(flow, locale))));
    let mut out = table(say(locale, "Monthly electricity balance", "Monatsbilanz Strom"), columns);
    for (month, _, _) in figures.months() {
        let index = usize::from(month - 1);
        let mut row = vec![month_name(month, locale).to_string()];
        row.extend([Carrier::Electricity, Carrier::OnSiteGeneration].map(|carrier| number(figures.carrier(carrier).monthly_kwh[index], 1, locale)));
        row.extend(Flow::ALL.map(|flow| number(figures.flow(flow).monthly_kwh[index], 1, locale)));
        out.rows.push(row);
    }
    out
}

/// 🧾️ What the run ignored or approximated, in the run's own words, and requested output it did not publish.
pub fn notes_table(figures: &LedgerFigures, locale: Locale) -> Table {
    let mut out = table(say(locale, "Ignored or approximated model content", "Ignorierte oder angenäherte Modellinhalte"), vec![say(locale, "Finding", "Befund").into(), say(locale, "Treatment", "Behandlung").into(), say(locale, "Concerns", "Betrifft").into()]);
    let language = say(locale, "en", "de");
    if figures.synthetic_weather {
        out.rows.push(vec![say(locale, "No weather file: the run used synthetic weather.", "Keine Wetterdatei: Der Lauf verwendete synthetisches Wetter.").into(), say(locale, "Approximated", "Angenähert").into(), "–".into()]);
    }
    for note in &figures.approximations {
        let text = coverage_text(&note.code, language).map_or_else(|| note.code.clone(), str::to_string);
        out.rows.push(vec![text, if note.ignored { say(locale, "Ignored", "Ignoriert") } else { say(locale, "Approximated", "Angenähert") }.into(), note.entities.join(", ")]);
    }
    for name in &figures.ignored_outputs {
        out.rows.push(vec![say(locale, "Requested output variable is not published.", "Angeforderte Ausgabevariable wird nicht veröffentlicht.").into(), say(locale, "Ignored", "Ignoriert").into(), name.clone()]);
    }
    out
}

/// 📅️ Energy per month and end use in kWh, purchased and ideal loads together.
pub fn monthly_table(figures: &LedgerFigures, measure: Measure) -> Table {
    let locale = measure.locale;
    let end_uses = figures.end_uses_kwh();
    let mut columns = vec![say(locale, "Month", "Monat").to_string()];
    columns.extend(end_uses.iter().map(|(end_use, _)| measure.heading(&format!("{}{}", end_use_label(*end_use, locale), approximate(figures, *end_use, locale)), Dimension::Energy)));
    let mut out = table(say(locale, "Monthly energy by end use", "Monatsenergie nach Verwendung"), columns);
    for (month, _, _) in figures.months() {
        let mut row = vec![month_name(month, locale).to_string()];
        row.extend(end_uses.iter().map(|(end_use, _)| measure.number(Some(Dimension::Energy), monthly_kwh(figures, *end_use, month), 0)));
        out.rows.push(row);
    }
    out
}

fn monthly_kwh(figures: &LedgerFigures, end_use: EndUse, month: u8) -> f64 {
    figures.meters.iter().filter(|meter| meter.end_use == end_use && meter.carrier != Carrier::OnSiteGeneration).map(|meter| meter.monthly_kwh[usize::from(month - 1)]).sum()
}

/// 📊️ Stacked monthly end-use columns; past seven end uses the smallest are folded into one.
pub fn monthly_chart(figures: &LedgerFigures, measure: Measure) -> ChartView {
    let locale = measure.locale;
    let mut end_uses = figures.end_uses_kwh();
    end_uses.sort_by(|a, b| b.1.total_cmp(&a.1));
    let months = figures.months();
    let values = |end_use: EndUse| measure.values(Some(Dimension::Energy), months.iter().map(|(month, _, _)| monthly_kwh(figures, end_use, *month)).collect());
    let shown = if end_uses.len() > 8 { 7 } else { end_uses.len() };
    let mut series: Vec<ChartSeries> = end_uses[..shown].iter().map(|(end_use, _)| ChartSeries { label: end_use_label(*end_use, locale).to_string(), values: values(*end_use) }).collect();
    if shown < end_uses.len() {
        let rest = end_uses[shown..].iter().fold(vec![0.0_f64; months.len()], |total, (end_use, _)| total.iter().zip(values(*end_use)).map(|(a, b)| a + b).collect());
        series.push(ChartSeries { label: say(locale, "Other", "Sonstiges").into(), values: rest });
    }
    ChartView { kind: ChartKind::StackedColumns, x_title: say(locale, "Month", "Monat").into(), y_title: measure.heading(say(locale, "Energy", "Energie"), Dimension::Energy), x_ticks: months.iter().enumerate().map(|(index, (month, _, _))| (index, month_name(*month, locale).to_string())).collect(), series, width: CHART_WIDTH, height: CHART_HEIGHT, decimal_comma: locale == Locale::De }
}

/// ⛰️ Peak loads and demands with the time they occurred.
pub fn peak_table(figures: &LedgerFigures, measure: Measure) -> Table {
    let locale = measure.locale;
    let ip = measure.system == crate::editor_config::display_units::UnitSystem::Ip;
    let mut out = table(say(locale, "Peaks (hourly means)", "Spitzen (Stundenmittel)"), vec![say(locale, "Quantity", "Größe").into(), if ip { say(locale, "Peak", "Spitze") } else { say(locale, "Peak [kW]", "Spitze [kW]") }.into(), say(locale, "Time", "Zeitpunkt").into()]);
    let mut row = |name: String, dimension: Option<Dimension>, peak: Peak| {
        if peak.watts > 0.0 {
            let name = if ip { format!("{name} [{}]", dimension.map_or("kW", |dimension| measure.system.symbol(dimension))) } else { name };
            out.rows.push(vec![name, measure.number(dimension, peak.watts / 1000.0, 2), time_label(figures, peak.hour, locale)]);
        }
    };
    row(format!("{}{}", say(locale, "Building heating load", "Gebäude-Heizlast"), approximate(figures, EndUse::Heating, locale)), Some(Dimension::Load), figures.load(Load::Heating).peak);
    row(format!("{}{}", say(locale, "Building cooling load", "Gebäude-Kühllast"), approximate(figures, EndUse::Cooling, locale)), Some(Dimension::Load), figures.load(Load::Cooling).peak);
    for carrier in Carrier::ALL.into_iter().filter(|carrier| carrier.is_purchased()) {
        row(consumption_label(carrier, locale), carrier_dimension(carrier, true), figures.carrier(carrier).peak);
    }
    for flow in [Flow::Import, Flow::Export] {
        row(flow_label(flow, locale).into(), None, figures.flow(flow).peak);
    }
    for zone in &figures.zones {
        row(format!("{}: {}", zone.spec.name, say(locale, "heating load", "Heizlast")), Some(Dimension::Load), zone.heating_peak);
        row(format!("{}: {}", zone.spec.name, say(locale, "cooling load", "Kühllast")), Some(Dimension::Load), zone.cooling_peak);
    }
    out
}

/// ⚖️ The zone air heat balance over the run: its terms add up to the outdoor-air-and-storage remainder.
/// Solar and total internal gains are stated beside it, they reach the air through the inside surfaces.
pub fn balance_table(figures: &LedgerFigures, zone: &ZoneFigures, measure: Measure) -> Table {
    let locale = measure.locale;
    let mut out = table(&format!("{}: {}", say(locale, "Zone air heat balance", "Raumluft-Wärmebilanz"), zone.spec.name), vec![say(locale, "Heat flow", "Wärmestrom").into(), measure.heading(say(locale, "Energy", "Energie"), Dimension::Energy)]);
    let heating = format!("{}{}", say(locale, "Heating delivered", "Zugeführte Heizwärme"), approximate(figures, EndUse::Heating, locale));
    let cooling = format!("{}{}", say(locale, "Cooling removed", "Abgeführte Kühlwärme"), approximate(figures, EndUse::Cooling, locale));
    for (name, kwh) in [
        (heating, zone.heating_kwh),
        (cooling, -zone.cooling_kwh),
        (say(locale, "Convective internal gains", "Konvektive innere Gewinne").into(), zone.convective_gains_kwh),
        (say(locale, "From inside surfaces to air", "Von Innenflächen an die Luft").into(), zone.surface_gain_kwh),
        (say(locale, "From air to inside surfaces", "Von der Luft an Innenflächen").into(), -zone.surface_loss_kwh),
        (say(locale, "Outdoor air exchange and storage (remainder)", "Außenluftwechsel und Speicherung (Rest)").into(), -zone.air_balance_remainder_kwh()),
        (say(locale, "For reference: solar through windows", "Zum Vergleich: Solarstrahlung durch Fenster").into(), zone.solar_kwh),
        (say(locale, "For reference: all internal gains", "Zum Vergleich: alle inneren Gewinne").into(), zone.internal_gains_kwh),
    ] {
        out.rows.push(vec![name, measure.number(Some(Dimension::Energy), kwh, 0)]);
    }
    out
}

/// 📈️ A selectable hourly quantity of the building or of one zone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trace {
    Carrier(Carrier),
    Load(Load),
    Flow(Flow),
    Series(usize),
}

fn exchanged(figures: &LedgerFigures, flow: Flow) -> bool {
    figures.flow(flow).monthly_kwh.iter().any(|kwh| *kwh != 0.0)
}

/// 📅️ The stable identity and localized caption of a stored reporting cadence.
fn series_cadence(period: Period, locale: Locale) -> (&'static str, &'static str) {
    match period {
        Period::Hour => ("hour", say(locale, "Hourly", "Stündlich")),
        Period::Day => ("day", say(locale, "Daily", "Täglich")),
        Period::Month => ("month", say(locale, "Monthly", "Monatlich")),
        Period::Run => ("run", say(locale, "Whole run", "Gesamter Lauf")),
    }
}

fn series_label(quantity: Quantity, cadence: &str, locale: Locale) -> String {
    format!("{} · {cadence}", quantity_label(quantity, locale))
}

/// 📈️ The traces of the building (`zone` `None`) or of one zone, with a stable id each.
pub fn traces(figures: &LedgerFigures, zone: Option<usize>, locale: Locale) -> Vec<(String, Trace, String)> {
    let mut out = Vec::new();
    if zone.is_none() {
        out.push(("heatingLoad".to_string(), Trace::Load(Load::Heating), say(locale, "Heating load [kW]", "Heizlast [kW]").to_string()));
        out.push(("coolingLoad".to_string(), Trace::Load(Load::Cooling), say(locale, "Cooling load [kW]", "Kühllast [kW]").to_string()));
        for carrier in Carrier::ALL.into_iter().filter(|carrier| figures.carrier(*carrier).annual_kwh() != 0.0) {
            let name = if carrier.is_purchased() { consumption_label(carrier, locale) } else { carrier_label(carrier, locale).to_string() };
            out.push((format!("carrier{}", carrier as u8), Trace::Carrier(carrier), format!("{name} [kW]")));
        }
        for flow in Flow::ALL.into_iter().filter(|flow| exchanged(figures, *flow)) {
            out.push((format!("flow{}", flow as u8), Trace::Flow(flow), format!("{} [kW]", flow_label(flow, locale))));
        }
    }
    for (index, series) in figures.series.iter().enumerate().filter(|(_, series)| series.spec.zone.map(usize::from) == zone) {
        let (period_id, cadence) = series_cadence(series.spec.period, locale);
        out.push((format!("series{}:{period_id}", series.spec.quantity.code()), Trace::Series(index), series_label(series.spec.quantity, cadence, locale)));
    }
    out
}

pub fn quantity_label(quantity: Quantity, locale: Locale) -> &'static str {
    match quantity {
        Quantity::AirTemperature => say(locale, "Air temperature [°C]", "Lufttemperatur [°C]"),
        Quantity::OperativeTemperature => say(locale, "Operative temperature [°C]", "Operative Temperatur [°C]"),
        Quantity::Pmv => say(locale, "Comfort vote PMV [-]", "Behaglichkeit PMV [-]"),
        Quantity::Heating => say(locale, "Heating load [kW]", "Heizlast [kW]"),
        Quantity::Cooling => say(locale, "Cooling load [kW]", "Kühllast [kW]"),
        Quantity::InternalGains => say(locale, "Internal gains [kW]", "Innere Gewinne [kW]"),
        Quantity::OutdoorTemperature => say(locale, "Outdoor temperature [°C]", "Außentemperatur [°C]"),
    }
}

fn is_power(quantity: Quantity) -> bool {
    matches!(quantity, Quantity::Heating | Quantity::Cooling | Quantity::InternalGains)
}

/// 📈️ One trace as `(first run hour, hours covered, value)` samples in the unit its label names.
pub fn samples<S: LedgerSource>(figures: &LedgerFigures, source: &S, trace: Trace) -> Vec<(u32, u32, f64)> {
    samples_in(figures, source, trace, 0..figures.hours_filled)
}

/// 🔎️ Read only original samples whose coverage intersects the requested window.
pub fn samples_in<S: LedgerSource>(figures: &LedgerFigures, source: &S, trace: Trace, hours: std::ops::Range<u32>) -> Vec<(u32, u32, f64)> {
    let (start, end) = (hours.start, hours.end.min(figures.hours_filled));
    if start >= end { return Vec::new(); }
    let hours = start..end;
    let hourly = |values: Vec<f64>| -> Vec<(u32, u32, f64)> {
        values.into_iter().enumerate().map(|(index, value)| (start + index as u32, 1, value * 0.001)).collect()
    };
    match trace {
        Trace::Carrier(carrier) => hourly(figures.carrier_hours_in(source, carrier, hours)),
        Trace::Flow(flow) => hourly(figures.flow_hours_in(source, flow, hours)),
        Trace::Load(load) => hourly(figures.load_hours_in(source, load, hours)),
        Trace::Series(index) => {
            let Some(series) = figures.series.get(index) else { return Vec::new() };
            let scale = if is_power(series.spec.quantity) { 0.001 } else { 1.0 };
            let period = series.spec.period;
            let months = if period == Period::Month { figures.months() } else { Vec::new() };
            let range = match period {
                Period::Hour => start as usize..end as usize,
                Period::Day => (start / 24) as usize..end.div_ceil(24) as usize,
                Period::Month => months.partition_point(|&(_, first, count)| first + count <= start)
                    ..months.partition_point(|&(_, first, _)| first < end),
                Period::Run => 0..1,
            };
            let first_sample = range.start;
            figures.series_values_in(source, index, range).into_iter().enumerate().map(|(sample, value)| {
                let sample = first_sample + sample;
                let (first, count) = match period {
                    Period::Hour => (sample as u32, 1),
                    Period::Day => {
                        let start = sample as u32 * 24;
                        (start, figures.hours_filled.saturating_sub(start).min(24))
                    }
                    Period::Month => months.get(sample).map_or((0, 0), |month| (month.1, month.2)),
                    Period::Run => (0, figures.hours_filled),
                };
                (first, count, value * scale)
            }).collect()
        }
    }
}

/// 🗓️ How long a window of the hourly chart is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Span {
    #[default]
    Run,
    Month,
    Week,
    Day,
}

impl Span {
    pub const ALL: [Self; 4] = [Self::Run, Self::Month, Self::Week, Self::Day];

    pub fn id(self) -> &'static str {
        match self {
            Self::Run => "run",
            Self::Month => "month",
            Self::Week => "week",
            Self::Day => "day",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|span| span.id() == id)
    }

    pub fn label(self, locale: Locale) -> &'static str {
        match self {
            Self::Run => say(locale, "Whole run", "Gesamter Lauf"),
            Self::Month => say(locale, "Month", "Monat"),
            Self::Week => say(locale, "Week", "Woche"),
            Self::Day => say(locale, "Day", "Tag"),
        }
    }

    /// 🗓️ `[start, end)` run hours of window `index`, clamped to the windows the run has, with that index.
    pub fn window(self, figures: &LedgerFigures, index: u32) -> (u32, u32, u32) {
        let filled = figures.hours_filled;
        let length = match self {
            Self::Run => return (0, filled, 0),
            Self::Month => {
                let months = figures.months();
                let index = (index as usize).min(months.len().saturating_sub(1));
                return months.get(index).map_or((0, filled, 0), |month| (month.1, month.1 + month.2, index as u32));
            }
            Self::Week => 168,
            Self::Day => 24,
        };
        let index = index.min(filled.saturating_sub(1) / length);
        (index * length, ((index + 1) * length).min(filled), index)
    }
}

/// 📉️ The samples of a window as a line chart and the visible hour of each point.
pub fn series_chart(figures: &LedgerFigures, samples: &[(u32, u32, f64)], label: &str, span: Span, start: u32, end: u32, locale: Locale) -> (ChartView, Vec<u32>) {
    let (hours, values): (Vec<u32>, Vec<f64>) = samples.iter().filter_map(|(first, count, value)| {
        let visible = (*first).max(start);
        (visible < end.min(first.saturating_add(*count))).then_some((visible, *value))
    }).unzip();
    let step = match span {
        Span::Run => 0,
        Span::Month => 168,
        Span::Week => 24,
        Span::Day => 6,
    };
    let x_ticks = hours
        .iter()
        .enumerate()
        .filter(|(index, hour)| *index == 0 || if step == 0 {
            date_of(figures.start, **hour).2 == 1 && **hour % 24 == 0
        } else {
            (**hour - start) % step == 0
        })
        .map(|(index, hour)| {
            let (_, month, day) = date_of(figures.start, *hour);
            let text = match span {
                Span::Run => month_name(month, locale).to_string(),
                Span::Day => format!("{:02}:00", hour % 24),
                _ => format!("{day} {}", month_name(month, locale)),
            };
            (index, text)
        })
        .collect();
    let chart = ChartView { kind: ChartKind::Lines, x_title: say(locale, "Time", "Zeit").into(), y_title: label.to_string(), x_ticks, series: vec![ChartSeries { label: label.to_string(), values }], width: CHART_WIDTH, height: CHART_HEIGHT, decimal_comma: locale == Locale::De };
    (chart, hours)
}

struct SeriesBucket {
    name: String,
    start: u32,
    end: u32,
    hours: u64,
    weighted: f64,
    minimum: f64,
    maximum: f64,
}

/// 📋️ The table behind the line chart: mean, minimum and maximum per month, day or hour of the window.
pub fn series_table(figures: &LedgerFigures, samples: &[(u32, u32, f64)], label: &str, span: Span, start: u32, end: u32, locale: Locale) -> Table {
    let mut out = table(label, [say(locale, "Period", "Zeitraum"), say(locale, "Mean", "Mittel"), say(locale, "Minimum", "Minimum"), say(locale, "Maximum", "Maximum")].map(str::to_string).to_vec());
    let bucket = |name, start, end| SeriesBucket { name, start, end, hours: 0, weighted: -0.0, minimum: f64::INFINITY, maximum: f64::NEG_INFINITY };
    let mut buckets: Vec<_> = match span {
        Span::Run => figures.months().into_iter()
            .map(|(month, first, count)| bucket(month_name(month, locale).to_string(), first, first.saturating_add(count))).collect(),
        Span::Month | Span::Week => (start..end).step_by(24).map(|first| {
            let (_, month, day) = date_of(figures.start, first);
            bucket(format!("{day} {}", month_name(month, locale)), first, first.saturating_add(24).min(end))
        }).collect(),
        Span::Day => (start..end).map(|hour| bucket(format!("{:02}:00", hour % 24 + 1), hour, hour + 1)).collect(),
    };
    let Some((first_period, last_period)) = buckets.first().zip(buckets.last()) else { return out };
    let (covered_start, covered_end) = (first_period.start, last_period.end);
    for &(first, count, value) in samples {
        let last = first.saturating_add(count);
        if last == first || last <= covered_start || first >= covered_end { continue; }
        let first_bucket = buckets.partition_point(|bucket| bucket.end <= first);
        for bucket in buckets[first_bucket..].iter_mut().take_while(|bucket| bucket.start < last) {
            let overlap = last.min(bucket.end).saturating_sub(first.max(bucket.start));
            if overlap == 0 { continue; }
            bucket.hours += u64::from(overlap);
            bucket.weighted += value * f64::from(overlap);
            bucket.minimum = bucket.minimum.min(value);
            bucket.maximum = bucket.maximum.max(value);
        }
    }
    out.rows.extend(buckets.into_iter().filter(|bucket| bucket.hours > 0).map(|bucket| {
        let mean = bucket.weighted / bucket.hours as f64;
        vec![bucket.name, number(mean, 2, locale), number(bucket.minimum, 2, locale), number(bucket.maximum, 2, locale)]
    }));
    out
}

/// ⏳️ The hourly values of a trace from highest to lowest, an hour counted as often as it was covered.
pub fn duration_values(samples: &[(u32, u32, f64)]) -> Vec<f64> {
    let mut values: Vec<f64> = samples.iter().flat_map(|(_, count, value)| std::iter::repeat_n(*value, *count as usize)).collect();
    values.sort_by(|a, b| b.total_cmp(a));
    values
}

/// 🔢️ The one-based rank of an hourly sample on the duration curve.
pub fn duration_rank(index: usize) -> usize { index + 1 }

pub fn duration_chart(values: &[f64], label: &str, locale: Locale) -> ChartView {
    let ticks = if values.is_empty() { Vec::new() } else { (0..=4).map(|quarter| (values.len() - 1) * quarter / 4).map(|index| (index, duration_rank(index).to_string())).collect() };
    ChartView { kind: ChartKind::Lines, x_title: say(locale, "Ranked hour [h]", "Rang der Stunde [h]").into(), y_title: label.to_string(), x_ticks: ticks, series: vec![ChartSeries { label: label.to_string(), values: values.to_vec() }], width: CHART_WIDTH, height: CHART_HEIGHT, decimal_comma: locale == Locale::De }
}

/// 📋️ The table behind the duration curve: the value exceeded for given shares of the run.
pub fn duration_table(values: &[f64], label: &str, locale: Locale) -> Table {
    let mut out = table(label, vec![say(locale, "Share of hours [%]", "Anteil der Stunden [%]").into(), say(locale, "Hours [h]", "Stunden [h]").into(), say(locale, "Value at least", "Wert mindestens").into()]);
    if values.is_empty() {
        return out;
    }
    for share in [0, 1, 5, 10, 25, 50, 75, 90, 100] {
        let index = (values.len() - 1) * share / 100;
        out.rows.push(vec![share.to_string(), (index + 1).to_string(), number(values[index], 2, locale)]);
    }
    out
}

/// 💱️ Captures exactly the currency and eight authored price slots of one calculation.
pub fn cost_basis(assumptions: &Assumptions) -> Option<cost_basis::CostBasis> {
    let inputs = [assumptions.electricity_per_kwh, assumptions.electricity_per_kw_month, assumptions.electricity_per_month, assumptions.electricity_export_per_kwh, assumptions.natural_gas_per_kwh, assumptions.district_heating_per_kwh, assumptions.district_cooling_per_kwh, assumptions.other_fuel_per_kwh];
    if assumptions.price_presence > 255 || inputs.iter().any(|rate| !rate.is_finite() || *rate < 0.0) { return None; }
    cost_basis::CostBasis::new(&assumptions.currency, std::array::from_fn(|index| (assumptions.price_presence & (1 << index) != 0).then_some(inputs[index])))
}

/// 💰️ Net cost is available only when every purchased carrier and exported unit has a price.
fn complete_net_cost<S: LedgerSource>(figures: &LedgerFigures, source: &S, assumptions: &Assumptions) -> Option<f64> {
    let used = |months: &[f64; 12]| months.iter().any(|value| *value != 0.0);
    let basis = cost_basis(assumptions)?;
    if used(&figures.flow(Flow::Import).monthly_kwh) && !basis.rate_is_present(0)
        || used(&figures.carrier(Carrier::NaturalGas).monthly_kwh) && !basis.rate_is_present(4)
        || used(&figures.carrier(Carrier::DistrictHeating).monthly_kwh) && !basis.rate_is_present(5)
        || used(&figures.carrier(Carrier::DistrictCooling).monthly_kwh) && !basis.rate_is_present(6)
        || used(&figures.carrier(Carrier::OtherFuel).monthly_kwh) && !basis.rate_is_present(7)
        || used(&figures.flow(Flow::Export).monthly_kwh) && !basis.rate_is_present(3) {
        return None;
    }
    let cost = costs(figures, source, assumptions).iter().map(|(_, cost)| cost).sum::<f64>() - export_revenue(figures, assumptions).unwrap_or(0.0);
    cost.is_finite().then_some(cost)
}

/// 🆚️ The figures two runs are compared by.
pub const COMPARED: usize = 13;
/// 💰️ Cost differences require matching recorded tariff and currency provenance.
pub const COST_COMPARISON_INDEX: usize = COMPARED - 1;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Comparable {
    pub values: [f64; COMPARED],
    pub basis: Option<cost_basis::CostBasis>,
}

/// 🆚️ Site, consumed and ideal-load energy, primary energy and emissions where the factors are set, intensity, load peaks, grid import peak,
/// comfortable share, unmet hours and net cost of one run.
pub fn comparable<S: LedgerSource>(figures: &LedgerFigures, source: &S, assumptions: &Assumptions) -> Comparable {
    let hours = figures.zones.iter().map(|_| f64::from(figures.hours_filled)).sum::<f64>();
    let comfortable = figures.zones.iter().map(|zone| f64::from(zone.comfort_hours)).sum::<f64>();
    Comparable {
        values: [
            figures.site_energy_kwh(),
            figures.consumed_energy_kwh(),
            figures.ideal_load_energy_kwh(),
            figures.weighted(&assumptions.factors, FactorKind::PrimaryEnergy).unwrap_or(f64::NAN),
            figures.weighted(&assumptions.factors, FactorKind::Emission).map_or(f64::NAN, |grams| grams * weighted_scale(FactorKind::Emission)),
            figures.energy_use_intensity().unwrap_or(f64::NAN),
            figures.load(Load::Heating).peak.watts / 1000.0,
            figures.load(Load::Cooling).peak.watts / 1000.0,
            figures.flow(Flow::Import).peak.watts / 1000.0,
            if hours > 0.0 { 100.0 * comfortable / hours } else { 0.0 },
            figures.zones.iter().map(|zone| f64::from(zone.unmet_heating_hours)).sum(),
            figures.zones.iter().map(|zone| f64::from(zone.unmet_cooling_hours)).sum(),
            complete_net_cost(figures, source, assumptions).unwrap_or(f64::NAN),
        ],
        basis: cost_basis(assumptions),
    }
}

/// 🆚️ Kept runs beside the current one; each kept column is followed by the current run's difference to it.
pub fn comparison_table(current: Comparable, kept: &[(String, Comparable)], measure: Measure) -> Table {
    let locale = measure.locale;
    let names = [
        say(locale, "Site energy [kWh]", "Endenergie [kWh]"),
        say(locale, "Energy consumption [kWh]", "Energieverbrauch [kWh]"),
        say(locale, "Ideal loads [kWh]", "Ideale Lasten [kWh]"),
        weighted_label(FactorKind::PrimaryEnergy, locale),
        weighted_label(FactorKind::Emission, locale),
        say(locale, "Energy use intensity [kWh/m²]", "Energiekennzahl [kWh/m²]"),
        say(locale, "Heating load peak [kW]", "Heizlastspitze [kW]"),
        say(locale, "Cooling load peak [kW]", "Kühllastspitze [kW]"),
        say(locale, "Grid import peak [kW]", "Netzbezugsspitze [kW]"),
        say(locale, "Comfortable hours [%]", "Behagliche Stunden [%]"),
        say(locale, "Heating load not delivered [h]", "Heizlast nicht geliefert [h]"),
        say(locale, "Cooling load not delivered [h]", "Kühllast nicht geliefert [h]"),
        say(locale, "Cost less export revenue (prices per run)", "Kosten abzüglich Einspeiseerlös (Preise je Lauf)"),
    ];
    let mut columns = vec![say(locale, "Figure", "Kennwert").to_string(), say(locale, "Current run", "Aktueller Lauf").to_string()];
    for (name, _) in kept {
        columns.push(name.clone());
        columns.push(format!("{} {name}", say(locale, "Current minus", "Aktuell minus")));
    }
    let mut out = table(say(locale, "Run comparison", "Laufvergleich"), columns);
    for (index, name) in names.into_iter().enumerate() {
        let dimension = compared_dimension(index);
        let value = |run: &Comparable| measure.value(dimension, run.values[index]);
        let display = |run: &Comparable| {
            let text = number(value(run), 1, locale);
            if index == COST_COMPARISON_INDEX && value(run).is_finite() { if let Some(basis) = run.basis { if !basis.currency().is_empty() { return format!("{text} {}", basis.currency()); } } }
            text
        };
        let mut row = vec![measure.relabel(name, dimension), display(&current)];
        for (_, run) in kept {
            row.push(display(run));
            let compatible = current.basis.zip(run.basis).is_some_and(|(a, b)| a.compatible(&b));
            row.push(if index == COST_COMPARISON_INDEX && !compatible { "–".to_string() } else { number(value(&current) - value(run), 1, locale) });
        }
        out.rows.push(row);
    }
    out
}

/// 📚️ Every table of the written report, in reading order.
pub fn report_tables<S: LedgerSource>(figures: &LedgerFigures, source: &S, assumptions: &Assumptions, kept: &[(String, Comparable)], measure: Measure) -> Vec<Table> {
    let locale = measure.locale;
    let mut tables = vec![notes_table(figures, locale), summary_table(figures, source, assumptions, measure), monthly_table(figures, measure), electricity_table(figures, locale), electricity_monthly_table(figures, locale), peak_table(figures, measure), comfort_table(figures, measure), comfort_notes_table(measure), environment_table(figures, assumptions, measure), factor_sources_table(&assumptions.factors, locale)];
    tables.extend(sizing_tables(figures, measure));
    tables.extend(figures.zones.iter().map(|zone| balance_table(figures, zone, measure)));
    if !kept.is_empty() {
        tables.push(comparison_table(comparable(figures, source, assumptions), kept, measure));
    }
    tables
}

/// 🧾️ The summary tables as one CSV file, each preceded by its title, figures with decimal points.
pub fn summary_csv<S: LedgerSource>(figures: &LedgerFigures, source: &S, assumptions: &Assumptions, kept: &[(String, Comparable)], measure: Measure) -> String {
    let locale = measure.locale;
    let mut out = String::new();
    let decimal_point = |text: &str| match locale {
        Locale::De if text.replace(',', ".").parse::<f64>().is_ok() => text.replace(',', "."),
        _ => text.to_string(),
    };
    for table in report_tables(figures, source, assumptions, kept, measure) {
        push_csv_record(&mut out, [table.title.as_str()]);
        push_csv_record(&mut out, &table.columns);
        for row in &table.rows {
            push_csv_record(&mut out, row.iter().map(|cell| decimal_point(cell)));
        }
        out.push_str("\r\n");
    }
    out
}

/// 🧾️ One row per run hour, with each published series labeled by its source reporting cadence.
pub fn series_csv<S: LedgerSource>(figures: &LedgerFigures, source: &S, measure: Measure) -> String {
    use std::fmt::Write as _;
    let locale = measure.locale;
    let mut header = vec![say(locale, "Hour", "Stunde").to_string(), say(locale, "Date", "Datum").to_string(), say(locale, "Hour ending", "Stunde bis").to_string()];
    let mut columns: Vec<Vec<(u32, u32, f64)>> = Vec::new();
    let watts = |values: Vec<f64>| -> Vec<(u32, u32, f64)> { values.into_iter().enumerate().map(|(hour, value)| (hour as u32, 1, value)).collect() };
    for (load, name) in [(Load::Heating, say(locale, "Heating load [W]", "Heizlast [W]")), (Load::Cooling, say(locale, "Cooling load [W]", "Kühllast [W]"))] {
        header.push(measure.relabel(name, Some(Dimension::Capacity)));
        columns.push(watts(measure.values(Some(Dimension::Capacity), figures.load_hours(source, load))));
    }
    for carrier in Carrier::ALL.into_iter().filter(|carrier| figures.carrier(*carrier).annual_kwh() != 0.0) {
        let name = if carrier.is_purchased() { consumption_label(carrier, locale) } else { carrier_label(carrier, locale).to_string() };
        let dimension = carrier_dimension(carrier, false);
        header.push(measure.relabel(&format!("{name} [W]"), dimension));
        columns.push(watts(measure.values(dimension, figures.carrier_hours(source, carrier))));
    }
    for flow in Flow::ALL.into_iter().filter(|flow| exchanged(figures, *flow)) {
        header.push(format!("{} [W]", flow_label(flow, locale)));
        columns.push(watts(figures.flow_hours(source, flow)));
    }
    for (index, series) in figures.series.iter().enumerate() {
        let zone = series.spec.zone.and_then(|zone| figures.zones.get(usize::from(zone)))
            .map_or_else(|| say(locale, "Site", "Standort").to_string(), |zone| format!("{} (#{})", zone.spec.name, zone.spec.id));
        let dimension = series_dimension(series.spec.quantity);
        let (_, cadence) = series_cadence(series.spec.period, locale);
        let label = series_label(series.spec.quantity, cadence, locale);
        header.push(format!("{zone}: {}", measure.relabel(&label, dimension)));
        columns.push(samples(figures, source, Trace::Series(index)).into_iter().map(|(first, count, value)| (first, count, measure.value(dimension, value))).collect());
    }
    let mut out = String::new();
    push_csv_record(&mut out, &header);
    let mut cursors = vec![0usize; columns.len()];
    for hour in 0..figures.hours_filled {
        let (year, month, day) = date_of(figures.start, hour);
        let _ = write!(out, "{hour},{year:04}-{month:02}-{day:02},{}", hour % 24 + 1);
        for (column, cursor) in columns.iter().zip(&mut cursors) {
            while column.get(*cursor).is_some_and(|(first, count, _)| first + count <= hour) {
                *cursor += 1;
            }
            out.push(',');
            if let Some((_, _, value)) = column.get(*cursor).filter(|(first, _, _)| *first <= hour) {
                let _ = write!(out, "{}", (value * 1000.0).round() / 1000.0);
            }
        }
        out.push_str("\r\n");
    }
    out
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// 📑️ The readable report: one self-contained HTML page in the chosen language.
pub fn report_html<S: LedgerSource>(figures: &LedgerFigures, source: &S, assumptions: &Assumptions, kept: &[(String, Comparable)], measure: Measure) -> String {
    let locale = measure.locale;
    let title = say(locale, "Energy simulation report", "Bericht zur Energiesimulation");
    let mut out = format!("<!DOCTYPE html>\n<html lang=\"{}\"><head><meta charset=\"utf-8\"><title>{title}</title><style>body{{font:14px system-ui,sans-serif;margin:2rem;color:#191919;background:#fff}}table{{border-collapse:collapse;margin:0 0 2rem}}caption{{text-align:left;font-weight:600;margin:0 0 .5rem}}th,td{{border:1px solid #ccc;padding:.25rem .5rem;text-align:right}}th:first-child,td:first-child{{text-align:left}}</style></head><body>\n<h1>{title}</h1>\n", say(locale, "en", "de"));
    let weather = if figures.synthetic_weather { say(locale, "synthetic", "synthetisch").to_string() } else { figures.location.clone() };
    out.push_str(&format!("<p>{}: {} · {}: {} / {} h</p>\n", say(locale, "Weather", "Wetter"), escape(&weather), say(locale, "Simulated", "Simuliert"), figures.hours_filled, figures.hours));
    for table in report_tables(figures, source, assumptions, kept, measure) {
        out.push_str(&format!("<table><caption>{}</caption><thead><tr>", escape(&table.title)));
        for column in &table.columns {
            out.push_str(&format!("<th scope=\"col\">{}</th>", escape(column)));
        }
        out.push_str("</tr></thead><tbody>\n");
        for row in &table.rows {
            out.push_str("<tr>");
            for cell in row {
                out.push_str(&format!("<td>{}</td>", escape(cell)));
            }
            out.push_str("</tr>\n");
        }
        out.push_str("</tbody></table>\n");
    }
    out.push_str("</body></html>\n");
    out
}

#[path = "📏️measure/🦀️.rs"]
mod measure;
pub use measure::*;
use crate::editor_config::display_units::Dimension;

#[path = "📐️sizing/🦀️.rs"]
mod sizing;
pub use sizing::*;
#[path = "🎯️setpoint-hours/🦀️.rs"]
mod setpoint_hours;
pub use setpoint_hours::*;

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
