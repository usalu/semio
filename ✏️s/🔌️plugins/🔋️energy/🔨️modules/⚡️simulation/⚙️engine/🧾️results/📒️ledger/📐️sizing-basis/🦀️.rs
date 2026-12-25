//! 📏️ What the ledger states about sizing: the design conditions, one zone's design loads, their byte
//! layout and their English and German texts.
//!
//! 🔗️ The loads are estimates from surface area and design temperature, the design days are not simulated.

use super::{put_text, LedgerSource, LEDGER_READ_BYTES};

/// 🧊️ The bytes one zone's design loads take in its summary record.
pub const ZONE_SIZING_BYTES: usize = 4 * 8;
const CONDITION_BYTES: usize = 38;
const FACTOR_BYTES: usize = 17;

/// 💧️ How a design day states its humidity: wet bulb or dew point in °C, or relative humidity from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DesignHumidity {
    Wetbulb(f64),
    Dewpoint(f64),
    Relative(f64),
}

/// 🌨️ One design day the loads were estimated for.
#[derive(Clone, Debug, PartialEq)]
pub struct DesignCondition {
    pub name: String,
    pub month: u8,
    pub day: u8,
    pub dry_bulb_max_c: f64,
    pub daily_range_k: f64,
    pub humidity: DesignHumidity,
    pub wind_speed_m_s: f64,
    pub solar_model: bool,
}

/// 🧭️ The conditions and factors of a sizing pass; `default_conditions` says none of them was authored.
#[derive(Clone, Debug, PartialEq)]
pub struct SizingBasis {
    pub heating: DesignCondition,
    pub cooling: DesignCondition,
    pub sizing_factor: f64,
    pub safety_factor: f64,
    pub default_conditions: bool,
}

/// 🏋️ An estimated design load and supply flow.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SizedLoad {
    pub load_w: f64,
    pub flow_m3_s: f64,
}

/// 🛖️ The estimated design loads of one zone, its multiplier not applied.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ZoneSizing {
    pub heating: SizedLoad,
    pub cooling: SizedLoad,
}

impl ZoneSizing {
    pub fn to_bytes(self) -> [u8; ZONE_SIZING_BYTES] {
        let mut bytes = [0; ZONE_SIZING_BYTES];
        for (target, value) in bytes.chunks_exact_mut(8).zip([self.heating.load_w, self.heating.flow_m3_s, self.cooling.load_w, self.cooling.flow_m3_s]) {
            target.copy_from_slice(&value.to_le_bytes());
        }
        bytes
    }

    pub fn from_bytes(bytes: [u8; ZONE_SIZING_BYTES]) -> Self {
        let value = |index: usize| f64::from_le_bytes(std::array::from_fn(|byte| bytes[index * 8 + byte]));
        Self { heating: SizedLoad { load_w: value(0), flow_m3_s: value(1) }, cooling: SizedLoad { load_w: value(2), flow_m3_s: value(3) } }
    }
}

/// 🧮️ The directory bytes [`encode_sizing_basis`] writes.
pub fn sizing_basis_bytes(basis: Option<&SizingBasis>) -> usize {
    1 + basis.map_or(0, |basis| 2 * CONDITION_BYTES + basis.heating.name.len().min(u16::MAX as usize) + basis.cooling.name.len().min(u16::MAX as usize) + FACTOR_BYTES)
}

/// ✍️ Appends the presence flag and the basis to a ledger directory.
pub fn encode_sizing_basis(basis: Option<&SizingBasis>, bytes: &mut Vec<u8>) {
    bytes.push(u8::from(basis.is_some()));
    let Some(basis) = basis else { return };
    for condition in [&basis.heating, &basis.cooling] {
        put_text(bytes, &condition.name);
        bytes.extend_from_slice(&[condition.month, condition.day]);
        bytes.extend_from_slice(&condition.dry_bulb_max_c.to_le_bytes());
        bytes.extend_from_slice(&condition.daily_range_k.to_le_bytes());
        let (kind, value) = match condition.humidity {
            DesignHumidity::Wetbulb(value) => (0u8, value),
            DesignHumidity::Dewpoint(value) => (1, value),
            DesignHumidity::Relative(value) => (2, value),
        };
        bytes.push(kind);
        bytes.extend_from_slice(&value.to_le_bytes());
        bytes.extend_from_slice(&condition.wind_speed_m_s.to_le_bytes());
        bytes.push(u8::from(condition.solar_model));
    }
    bytes.extend_from_slice(&basis.sizing_factor.to_le_bytes());
    bytes.extend_from_slice(&basis.safety_factor.to_le_bytes());
    bytes.push(u8::from(basis.default_conditions));
}

fn take<const N: usize, S: LedgerSource>(source: &S, offset: &mut usize) -> Option<[u8; N]> {
    let mut bytes = [0; N];
    source.read(*offset, &mut bytes).then_some(())?;
    *offset += N;
    Some(bytes)
}

fn condition<S: LedgerSource>(source: &S, offset: &mut usize) -> Option<DesignCondition> {
    let mut name = vec![0; usize::from(u16::from_le_bytes(take(source, offset)?))];
    for chunk in name.chunks_mut(LEDGER_READ_BYTES) {
        source.read(*offset, chunk).then_some(())?;
        *offset += chunk.len();
    }
    let [month, day] = take(source, offset)?;
    let dry_bulb_max_c = f64::from_le_bytes(take(source, offset)?);
    let daily_range_k = f64::from_le_bytes(take(source, offset)?);
    let [kind] = take(source, offset)?;
    let value = f64::from_le_bytes(take(source, offset)?);
    let humidity = match kind {
        0 => DesignHumidity::Wetbulb(value),
        1 => DesignHumidity::Dewpoint(value),
        2 => DesignHumidity::Relative(value),
        _ => return None,
    };
    let wind_speed_m_s = f64::from_le_bytes(take(source, offset)?);
    let [solar] = take(source, offset)?;
    Some(DesignCondition { name: String::from_utf8(name).ok()?, month, day, dry_bulb_max_c, daily_range_k, humidity, wind_speed_m_s, solar_model: solar != 0 })
}

/// 🔎️ Reads what [`encode_sizing_basis`] wrote and moves `offset` past it; `None` for a cut or foreign image.
pub fn decode_sizing_basis<S: LedgerSource>(source: &S, offset: &mut usize) -> Option<Option<SizingBasis>> {
    let [present] = take(source, offset)?;
    if present == 0 {
        return Some(None);
    }
    let heating = condition(source, offset)?;
    let cooling = condition(source, offset)?;
    let sizing_factor = f64::from_le_bytes(take(source, offset)?);
    let safety_factor = f64::from_le_bytes(take(source, offset)?);
    let [default_conditions] = take(source, offset)?;
    Some(Some(SizingBasis { heating, cooling, sizing_factor, safety_factor, default_conditions: default_conditions != 0 }))
}

/// 🗣️ `(key, English, German)` of every text a sizing table shows.
pub const SIZING_TEXTS: [(&str, &str, &str); 7] = [
    ("sizing-title", "Zone sizing (estimate)", "Zonenauslegung (Schätzung)"),
    ("sizing-estimate", "Estimated from surface area, volume and design temperatures; the design days are not simulated.", "Aus Oberfläche, Volumen und Auslegungstemperaturen geschätzt; die Auslegungstage werden nicht simuliert."),
    ("sizing-default-conditions", "Default design conditions, not read from the model.", "Standard-Auslegungsbedingungen, nicht aus dem Modell gelesen."),
    ("sizing-heating-load", "Heating design load [W]", "Heizlast [W]"),
    ("sizing-heating-flow", "Heating supply flow [m³/s]", "Zuluftstrom Heizen [m³/s]"),
    ("sizing-cooling-load", "Cooling design load [W]", "Kühllast [W]"),
    ("sizing-cooling-flow", "Cooling supply flow [m³/s]", "Zuluftstrom Kühlen [m³/s]"),
];

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
