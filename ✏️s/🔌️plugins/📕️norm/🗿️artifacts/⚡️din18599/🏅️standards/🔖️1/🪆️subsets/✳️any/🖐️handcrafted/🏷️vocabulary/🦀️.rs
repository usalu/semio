//! 🏷️ The vocabulary of DIN V 18599 in English and German: the terms of the standard every handcrafted window, column and empty state is written in (Nutzungsprofil, Endenergie, Primärenergie, Erzeugung, Speicherung, Verteilung, Übergabe).
//!
//! 🔗️ DIN V 18599-1 (Begriffe), -2 (Nutz- und Endenergiebedarf), -5 (Heizsysteme), -10 (Nutzungsrandbedingungen).

use semio_s_plugin_norm_app_surface::chrome;
use semio_ui_locale::Locale;

/// 🏷️ An English and German term.
pub type Term = (&'static str, &'static str);

/// 🗣️ The term in the locale.
pub fn t(term: Term, locale: Locale) -> String {
    chrome(term.0, term.1, locale)
}

/// 🔢️ A number to `decimals` places in the decimal notation of the locale.
pub fn num(value: f64, decimals: usize, locale: Locale) -> String {
    let text = format!("{value:.decimals$}");
    if locale == Locale::De { text.replace('.', ",") } else { text }
}

pub const BUILDING: Term = ("Building", "Gebäude");
pub const ZONE: Term = ("Zone", "Zone");
pub const ZONES: Term = ("Zones", "Zonen");
pub const USAGE_PROFILE: Term = ("Usage profile", "Nutzungsprofil");
pub const USAGE_PROFILES: Term = ("Usage profiles", "Nutzungsprofile");
pub const NET_FLOOR_AREA: Term = ("Net floor area [m²]", "Nettogrundfläche [m²]");
pub const VOLUME: Term = ("Volume [m³]", "Volumen [m³]");
pub const THETA_HEAT: Term = ("Heating setpoint θ_i,h [°C]", "Heizsolltemperatur θ_i,h [°C]");
pub const THETA_COOL: Term = ("Cooling setpoint θ_i,c [°C]", "Kühlsolltemperatur θ_i,c [°C]");
pub const OCCUPANTS: Term = ("Occupants", "Personen");
pub const INTERNAL_GAINS: Term = ("Internal heat gains [W/m²]", "Interne Wärmequellen [W/m²]");
pub const LIGHTING_POWER: Term = ("Lighting power [W/m²]", "Beleuchtungsleistung [W/m²]");
pub const THERMAL_MASS: Term = ("Thermal mass class (C_wirk)", "Wärmespeicherklasse (C_wirk)");
pub const ADD_ZONE: Term = ("Add zone (copy of the last)", "Zone hinzufügen (Kopie der letzten)");
pub const REMOVE_ZONE: Term = ("Remove zone", "Zone entfernen");
pub const NO_ZONES: Term = ("No zone yet", "Noch keine Zone");
pub const SELECT_IN_MODEL: Term = ("Select in the model", "Im Modell wählen");
pub const HEATING_DEMAND: Term = ("Net heating demand Q_h,b", "Nutzheizwärmebedarf Q_h,b");
pub const COOLING_DEMAND: Term = ("Net cooling demand Q_c,b", "Nutzkältebedarf Q_c,b");
pub const PER_YEAR: Term = ("kWh/a", "kWh/a");
pub const KWH: Term = ("kWh", "kWh");
pub const YEAR: Term = ("Year", "Jahr");
pub const MONTH_TABLE: Term = ("Monthly table", "Monatstabelle");
pub const ANNUAL_DEMAND: Term = ("Annual demand per zone", "Jahresbedarf je Zone");
pub const SPECIFIC: Term = ("per net floor area", "je Nettogrundfläche");
pub const PEAK_MONTH: Term = ("peak month", "Spitzenmonat");
pub const GENERATION: Term = ("Generation", "Erzeugung");
pub const STORAGE: Term = ("Storage", "Speicherung");
pub const DISTRIBUTION: Term = ("Distribution", "Verteilung");
pub const TRANSFER: Term = ("Transfer", "Übergabe");
pub const EFFICIENCY: Term = ("Efficiency η", "Wirkungsgrad η");
pub const ENERGY_IN: Term = ("In", "Eingang");
pub const ENERGY_OUT: Term = ("Out", "Ausgang");
pub const LOSS: Term = ("Loss", "Verlust");
pub const HEATING_CHAIN: Term = ("Heating system chain", "Heizungs-Anlagenkette");
pub const CHAIN_ORDER: Term = ("generation → storage → distribution → transfer", "Erzeugung → Speicherung → Verteilung → Übergabe");
pub const SYSTEM_EFFICIENCY: Term = ("System efficiency η_sys", "Anlagennutzungsgrad η_sys");
pub const CARRIER: Term = ("Energy carrier", "Energieträger");
pub const PRIMARY_FACTOR: Term = ("Primary energy factor f_P", "Primärenergiefaktor f_P");
pub const DHW: Term = ("Domestic hot water", "Trinkwarmwasser");
pub const DHW_STORAGE_LOSS: Term = ("Storage loss [kWh/a]", "Speicherverlust [kWh/a]");
pub const DHW_DISTRIBUTION_LOSS: Term = ("Distribution loss [kWh/a]", "Verteilverlust [kWh/a]");
pub const GEG_PRIMARY: Term = ("Primary energy verification (GEG)", "Nachweis Primärenergie (GEG)");
pub const USEFUL: Term = ("Useful energy", "Nutzenergie");
pub const FINAL: Term = ("Final energy", "Endenergie");
pub const PRIMARY: Term = ("Primary energy", "Primärenergie");
pub const ENERGY_FLOW: Term = ("Energy flow: useful, final, primary", "Energiefluss: Nutz-, End-, Primärenergie");
pub const SERVICES: Term = ("Services", "Dienste");
pub const TOTAL: Term = ("Total", "Summe");
pub const FACTORS: Term = ("Primary energy factors by carrier", "Primärenergiefaktoren je Energieträger");
pub const NO_CHECK: Term = ("No verification computed", "Kein Nachweis berechnet");

/// 📅️ The twelve months, January first.
pub const MONTHS: [Term; 12] = [("Jan", "Jan"), ("Feb", "Feb"), ("Mar", "Mär"), ("Apr", "Apr"), ("May", "Mai"), ("Jun", "Jun"), ("Jul", "Jul"), ("Aug", "Aug"), ("Sep", "Sep"), ("Oct", "Okt"), ("Nov", "Nov"), ("Dec", "Dez")];

/// 🏷️ The Nutzungsprofile of DIN V 18599-10 by wire code.
pub const USAGE_PROFILE_CHOICES: [(&str, Term); 3] = [("WFH", ("Residential", "Wohnen")), ("Office", ("Office", "Büro")), ("School", ("School", "Schule"))];

/// 🧱️ The Wärmespeicherklassen of DIN V 18599-2 by wire code.
pub const MASS_CLASS_CHOICES: [(&str, Term); 4] = [("Light", ("Light (50 Wh/(m²·K))", "Leicht (50 Wh/(m²·K))")), ("Medium", ("Medium (90 Wh/(m²·K))", "Mittel (90 Wh/(m²·K))")), ("Heavy", ("Heavy (130 Wh/(m²·K))", "Schwer (130 Wh/(m²·K))")), ("Custom", ("Custom value", "Benutzerdefinierter Wert"))];

/// ⛽️ The energy carriers of GEG Annex 4 by wire code.
pub const CARRIER_CHOICES: [(&str, Term); 10] = [
    ("natural_gas", ("Natural gas", "Erdgas")),
    ("heating_oil", ("Heating oil", "Heizöl")),
    ("electricity", ("Electricity (grid mix)", "Strom (Netzmix)")),
    ("district_heating", ("District heating", "Fernwärme")),
    ("biomass", ("Wood", "Holz")),
    ("lpg", ("Liquid petroleum gas", "Flüssiggas")),
    ("hard_coal", ("Hard coal", "Steinkohle")),
    ("lignite", ("Lignite", "Braunkohle")),
    ("biogas", ("Biogas", "Biogas")),
    ("bio_oil", ("Bio-oil", "Bioöl")),
];

/// 🔎️ The term of a wire code, the code itself when it is not listed.
pub fn choice_name(choices: &[(&str, Term)], code: &str, locale: Locale) -> String {
    choices.iter().find(|(wire, _)| *wire == code).map_or_else(|| code.to_owned(), |(_, term)| t(*term, locale))
}
