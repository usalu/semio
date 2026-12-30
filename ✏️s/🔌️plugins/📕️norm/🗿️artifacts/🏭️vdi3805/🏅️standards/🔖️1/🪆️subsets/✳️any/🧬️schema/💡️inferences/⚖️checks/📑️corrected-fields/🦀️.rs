//! 📑️ Shared report facts from published VDI 3805 record corrections.

#[path = "🔧️heating-valve-fields/🦀️.rs"]
mod heating_valve_fields;

#[path = "🚰️pump-hybrid-fields/🦀️.rs"]
mod pump_hybrid_fields;

#[path = "🌬️air-terminal-fields/🦀️.rs"]
mod air_terminal_fields;

#[path = "🌡️panel-heating-fields/🦀️.rs"]
mod panel_heating_fields;

#[path = "🚽️installation-element-fields/🦀️.rs"]
mod installation_element_fields;

#[path = "🛢️storage-fields/🦀️.rs"]
mod storage_fields;

#[path = "🎛️ventilation-unit-fields/🦀️.rs"]
mod ventilation_unit_fields;

#[path = "🔩️actuator-fields/🦀️.rs"]
mod actuator_fields;

#[path = "⚡️cogeneration-fields/🦀️.rs"]
mod cogeneration_fields;

#[path = "🚰️pipe-record-fields/🦀️.rs"]
mod pipe_record_fields;

#[path = "🌡️ceiling-module-fields/🦀️.rs"]
mod ceiling_module_fields;

#[path = "🚿️outlet-setting-fields/🦀️.rs"]
mod outlet_setting_fields;

/// 🗂️ The observed fields and violations of one applicable correction.
#[derive(Debug, PartialEq, Eq)]
pub struct CorrectedFields {
    pub check_id: &'static str,
    pub correction: &'static str,
    pub positions: Vec<usize>,
    pub invalid: Vec<usize>,
}

/// 🧱️ Under the current Part 4 edition, correction 04-0008 leaves the material description (field 6) of a pump shaft blank for the listed materials 1 and 2.
pub fn apply_part4_material_description(result: &mut CorrectedFields, sheet: u16, family: &str, fields: &[String], date: u32, current: bool) {
    let field = |position: usize| fields.get(position - 1).map(|value| value.trim()).filter(|value| !value.is_empty());
    if sheet != 4 || family != "710.04" || !current || date < 202207 || !matches!(field(5).and_then(|value| value.parse::<u8>().ok()), Some(1 | 2)) {
        return;
    }
    result.positions.push(6);
    if field(6).is_some() {
        result.invalid.push(6);
    }
    for positions in [&mut result.positions, &mut result.invalid] {
        positions.sort_unstable();
        positions.dedup();
    }
}

/// 🧾️ A Part 18 TGA record needs the published extension reviewed when present.
pub fn part18_tga_scope(sheet: u16, family: &str, date: u32) -> bool {
    sheet == 18 && family == "800" && date >= 201408
}

/// 🔌️ A Part 20 connection record needs the added designations reviewed when present.
pub fn part20_connection_scope(sheet: u16, family: &str, date: u32) -> bool {
    sheet == 20 && family == "970.01" && date >= 201901
}

/// 🪪️ A Part 27 record 100 needs its published identity encoding reconciled with the native projection.
pub fn part27_identity_scope(sheet: u16, family: &str, date: u32) -> bool {
    sheet == 27 && family == "100" && date >= 202507
}

/// 📋️ Assess the published field rules for the product sheet and correction month.
pub fn published_record_fields(sheet: u16, family: &str, fields: &[String], date: u32) -> Option<CorrectedFields> {
    match sheet {
        2 => heating_valve_fields::corrected_fields(family, fields, date),
        4 => pump_hybrid_fields::corrected_fields(family, fields, date),
        5 => air_terminal_fields::corrected_fields(family, fields, date),
        18 => panel_heating_fields::corrected_fields(family, fields, date),
        20 => storage_fields::corrected_fields(family, fields, date),
        21 => installation_element_fields::corrected_fields(family, fields, date),
        23 => ventilation_unit_fields::corrected_fields(family, fields, date),
        24 => actuator_fields::corrected_fields(family, fields, date),
        26 => cogeneration_fields::corrected_fields(family, fields, date),
        27 => ceiling_module_fields::corrected_fields(family, fields, date),
        29 => pipe_record_fields::corrected_fields(family, fields, date),
        32 => outlet_setting_fields::corrected_fields(family, fields, date),
        _ => None,
    }
}
