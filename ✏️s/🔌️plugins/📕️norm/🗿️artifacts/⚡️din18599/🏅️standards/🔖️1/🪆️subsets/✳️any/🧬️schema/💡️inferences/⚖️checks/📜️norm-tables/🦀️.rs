//! 📜️ DIN V 18599 and GEG norm tables: primary energy factors, reference U-values, hours, air change and profile constants.

use super::*;

//#region 📜️NormTables
/// ⛽ GEG Anlage 4 — Primärenergiefaktoren f_P [-].
pub mod geg_anlage4_primary_energy_factors {
    pub const NATURAL_GAS: f64 = 1.1;
    pub const HEATING_OIL: f64 = 1.1;
    pub const ELECTRICITY_GRID: f64 = 1.8;
    pub const BIOMASS: f64 = 0.2;

    /// ⚖️ One Annex 4 row and its non-renewable primary-energy factor where fixed.
    pub struct Factor {
        pub carrier: &'static str,
        pub en: &'static str,
        pub de: &'static str,
        pub factor: Option<f64>,
    }

    const fn fixed(carrier: &'static str, en: &'static str, de: &'static str, factor: f64) -> Factor {
        Factor { carrier, en, de, factor: Some(factor) }
    }

    pub const ROWS: &[Factor; 16] = &[
        fixed("heating_oil", "Heating oil", "Heizöl", HEATING_OIL),
        fixed("natural_gas", "Natural gas", "Erdgas", NATURAL_GAS),
        fixed("lpg", "Liquid petroleum gas", "Flüssiggas", 1.1),
        fixed("hard_coal", "Hard coal", "Steinkohle", 1.1),
        fixed("lignite", "Lignite", "Braunkohle", 1.2),
        fixed("biogas", "Biogas", "Biogas", 1.1),
        fixed("bio_oil", "Bio-oil", "Bioöl", 1.1),
        fixed("biomass", "Wood", "Holz", BIOMASS),
        fixed("electricity", "Grid electricity", "Netzstrom", ELECTRICITY_GRID),
        fixed("local_renewable_electricity", "Building-associated PV or wind electricity", "Gebäudenaher Photovoltaik- oder Windstrom", 0.0),
        fixed("cogeneration_displacement_mix", "CHP displacement electricity mix", "Verdrängungsstrommix für KWK", 2.8),
        fixed("environmental_heat", "Geothermal, solar thermal or ambient heat", "Erdwärme, Geothermie, Solarthermie oder Umgebungswärme", 0.0),
        fixed("environmental_cooling", "Ground or ambient cooling", "Erdkälte oder Umgebungskälte", 0.0),
        fixed("waste_heat", "Waste heat", "Abwärme", 0.0),
        Factor { carrier: "cogeneration_heat", en: "Building-integrated or nearby CHP heat", de: "Gebäudeintegrierte oder gebäudenahe KWK-Wärme", factor: None },
        fixed("municipal_waste", "Municipal waste", "Siedlungsabfälle", 0.0),
    ];
}

/// 🧱 GEG Annex 1 items 1.1–1.4 and 1.7, reference thermal transmittances [W/(m²·K)] for the represented residential components.
pub mod geg_anlage1_reference_u {
    pub const WALL_AND_FLOOR_TO_OUTDOORS: f64 = 0.28;
    pub const WALL_AND_FLOOR_TO_GROUND_OR_UNHEATED: f64 = 0.35;
    pub const ROOF: f64 = 0.20;
    pub const WINDOW: f64 = 1.3;
    pub const ROOF_GLAZING: f64 = 1.4;
    pub const ROOF_DOME: f64 = 2.7;
    pub const DOOR: f64 = 1.8;
}

/// 🌬️ Residential reference minimum outdoor air change for the central extract system under GModG Annex 1 item 9.
pub const GEG_ANLAGE1_REFERENCE_OUTDOOR_AIR_CHANGE_1_H: f64 = 0.50;

/// 🌡️ GEG Anlage 1 / Anlage 2 — Wärmebrückenzuschlag der Referenzausführung ΔU_WB [W/(m²·K)].
pub const GEG_ANLAGE1_DELTA_U_WB_REF: f64 = 0.05;

/// ❔️ Flat thermal-bridge surcharge for details without proof of equivalence [W/(m²·K)], DIN V 18599-2:2018-09 §6.2.5. UNVERIFIED: written from memory, never compared with the print; it may withhold a pass but never cause a failure.
pub const UNVERIFIED_DELTA_U_WB_WITHOUT_PROOF: f64 = 0.10;

/// 🔥 GEG Anlage 1 Tabelle 1 — Teillastwirkungsgrade der Referenz-Wärmeerzeugung/-verteilung/-speicherung/-übergabe [-].
pub mod geg_anlage1_tabelle1_heating_eta {
    pub const GENERATION: f64 = 0.95;
    pub const DISTRIBUTION: f64 = 0.95;
    pub const STORAGE: f64 = 0.98;
    pub const TRANSFER: f64 = 0.95;
    pub const SYSTEM_PRODUCT: f64 = GENERATION * DISTRIBUTION * STORAGE * TRANSFER;
}

/// 🪟 GEG Anlage 1 — Referenz-g-Wert Fenster [-].
pub const GEG_ANLAGE1_WINDOW_G_REF: f64 = 0.60;

/// ⏱️ Generic annual fan-hour estimates for zones without an applicable explicit schedule.
pub mod din_v_18599_10_fan_hours {
    pub const RESIDENTIAL_WFH: f64 = 5000.0;
    pub const OFFICE: f64 = 2500.0;
    pub const SCHOOL: f64 = 2000.0;
}

/// 💡 Eigene Vergleichswerte der flächenbezogenen Beleuchtungsleistung [W/m²] je Nutzungsprofil; DIN V 18599-4 nennt keinen Grenzwert.
pub mod own_lighting_power_density {
    pub const RESIDENTIAL: f64 = 10.0;
    pub const OFFICE: f64 = 12.0;
    pub const SCHOOL: f64 = 15.0;
}

/// 🚿 DIN V 18599-10 — Nutzwärmebedarf Trinkwarmwasser q_w [kWh/(Person·a)].
pub mod din_v_18599_10_dhw_specific {
    pub const RESIDENTIAL: f64 = 500.0;
    pub const OFFICE: f64 = 100.0;
    pub const SCHOOL: f64 = 150.0;
}

/// 🚿 Eigene Zuschläge auf die Nutzenergie (Speicher / Verteilung) für den Vergleichswert; DIN V 18599-8 nennt keinen Grenzwert.
pub mod own_dhw_loss_allowances {
    pub const STORAGE_OF_USEFUL: f64 = 0.25;
    pub const DISTRIBUTION_OF_USEFUL: f64 = 0.20;
    pub const STORAGE_FLOOR_KWH_A: f64 = 50.0;
    pub const DISTRIBUTION_FLOOR_KWH_A: f64 = 30.0;
}


/// ⚙️ Eigener Vergleichswert des Gesamtwirkungsgrads der Heizung η_sys [-]; DIN V 18599-5 nennt keinen Mindestwert.
pub const OWN_HEATING_SYSTEM_EFFICIENCY: f64 = 0.85;

/// 🧊 Eigener Vergleichswert des Kühlbedarfs als Anteil am Heizwärmebedarf [-]; DIN V 18599-7 nennt keine solche Grenze.
pub const OWN_COOLING_TO_HEATING_RATIO: f64 = 0.5;

/// 📐 GEG § 16, maximum ratio of the actual specific transmission loss to the same-geometry reference.
pub const GEG_SECTION_16_HT_PRIME_RATIO: f64 = 1.0;

/// 🎛️ DIN V 18599-11 — Korrekturfaktoren f_BAC auf den Endenergiebedarf nach Automationsklasse.
pub mod din_v_18599_11_automation_factor {
    pub const CLASS_A: f64 = 0.88;
    pub const CLASS_B: f64 = 0.93;
    pub const CLASS_C: f64 = 0.97;
    pub const CLASS_D: f64 = 1.00;
}

/// 🧱 DIN V 18599-2 — Temperaturkorrekturfaktoren F_x für angrenzende Bereiche [-].
pub mod din_v_18599_2_adjacency_fx {
    pub const OUTDOOR: f64 = 1.0;
    pub const GROUND: f64 = 0.6;
    pub const UNHEATED: f64 = 0.5;
    pub const HEATED: f64 = 0.0;
}

/// 🌡️ DIN V 18599-10:2018-09 — Raumsolltemperaturen der Nutzungsrandbedingungen (Wohnen: Tabelle 4, Nichtwohnen: Raumklima je Nutzung) und Ansatz der inneren Gewinne.
pub mod din_v_18599_10_zone_defaults {
    pub const THETA_I_HEAT_C: f64 = 20.0;
    pub const THETA_I_COOL_RESIDENTIAL_C: f64 = 25.0;
    pub const THETA_I_COOL_NON_RESIDENTIAL_C: f64 = 24.0;
    pub const INTERNAL_GAINS_W_M2: f64 = 3.5;
}

/// 📊 DIN V 18599-2 (EN ISO 13790 12.2.1.1) — Ausnutzungsgrad, Zahlenparameter a = a0 + τ/τ0 mit a0 = 1.
pub const DIN_V_18599_2_UTILIZATION_A0: f64 = 1.0;

/// ⏲️ DIN V 18599-2 — Bezugs-Zeitkonstante τ0 [h] des Ausnutzungsgrads.
pub const DIN_V_18599_2_UTILIZATION_TAU0_H: f64 = 16.0;

/// 🧱 DIN V 18599-2 — wirksame Wärmespeicherfähigkeit C_wirk je Nettogrundfläche [Wh/(m²·K)] nach Bauartklasse.
pub mod din_v_18599_2_c_wirk_wh_m2k {
    pub const LIGHT: f64 = 50.0;
    pub const MEDIUM: f64 = 90.0;
    pub const HEAVY: f64 = 130.0;
}

/// 🌬️ DIN V 18599-1 — ρ·c_a Volumenstrom-Kennwert [Wh/(m³·K)] ≡ [W/(m³/h·K)].
pub const DIN_V_18599_1_RHO_CA: f64 = 0.34;

/// 🗓️ DIN V 18599-1 — Tage je Monat d_m der Monatsbilanz (Nicht-Schaltjahr), Monatsstunden = 24 · d_m.
pub const DIN_V_18599_1_DAYS_PER_MONTH: [f64; 12] = [31.0, 28.0, 31.0, 30.0, 31.0, 30.0, 31.0, 31.0, 30.0, 31.0, 30.0, 31.0];

/// 🔥 Numerische Untergrenze für η_sys (Schutz vor Division durch 0) [-].
pub const DIN_V_18599_5_ETA_SYS_FLOOR: f64 = 0.05;

/// 🧊 Eigene Untergrenze der Kälte-Leistungszahl gegen eine Division durch null; die Bilanz weist ihre Verwendung aus.
pub const COOLING_EER_FLOOR: f64 = 0.5;

/// ⚖️ GModG §§15, 18 — Höchstwert des Primärenergiebedarfs als Anteil von Q_P,Ref; ein erfasster Faktor darf ihn nur verschärfen.
pub const GEG_SECTION10_QP_FACTOR_DEFAULT: f64 = 0.55;

/// 💡 DIN V 18599-10 — jährliche Beleuchtungsvollbenutzungsstunden t_L [h/a] je Nutzungsprofil.
pub mod din_v_18599_10_lighting_hours {
    pub const WFH: f64 = 1700.0;
    pub const OFFICE: f64 = 2500.0;
    pub const SCHOOL: f64 = 1800.0;
}

/// 🌬️ DIN V 18599-10 — Außenluftwechsel n_Außen [1/h] bezogen auf Nettovolumen.
pub mod din_v_18599_10_outdoor_air_change {
    pub const WFH: f64 = 0.5;
    pub const OFFICE: f64 = 1.0;
    pub const SCHOOL: f64 = 1.5;
}

/// 📐 DIN V 18599-1 §6.1.1 — Nettoluftvolumen / Bruttovolumen V/V_e (Standardfaktor).
pub const DIN_V_18599_1_NET_TO_GROSS_VOLUME_RATIO: f64 = 0.80;

/// 🌬️ DIN V 18599-2 — Infiltrationsluftwechsel n_inf bezogen auf V_e [1/h].
pub const DIN_V_18599_2_INFILTRATION_N_INF: f64 = 0.2;
//#endregion 📜️NormTables
