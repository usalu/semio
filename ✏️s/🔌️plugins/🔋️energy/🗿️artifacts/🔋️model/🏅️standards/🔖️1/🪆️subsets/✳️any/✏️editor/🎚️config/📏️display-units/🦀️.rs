//! 📏️ Display units: the SI or inch-pound (IP) preference and the one table of conversions. The model, its
//! mutations and every command value without a `unit` argument stay SI; only what a person reads or types is converted.
//!
//! The factors are the correctly rounded values of exact definitions, listed with each rational factor in
//! `🧪️tests/🧫️fixtures/🔣️.json`: NIST SP 811 (foot, inch, pound, international-table Btu, Fahrenheit, mile,
//! conventional inch of water) and NIST Handbook 44 appendix C (US gallon). <https://www.nist.gov/pml/special-publication-811>

use semio_ui_locale::Locale;

/// 🌐️ The unit system a person reads and types in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UnitSystem {
    #[default]
    Si,
    Ip,
}

/// 📐️ One convertible quantity; its row of [`UNITS`] has the same position.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dimension {
    Length,
    Thickness,
    Millimetre,
    Area,
    LeakageArea,
    SquareCentimetre,
    Volume,
    Litre,
    Temperature,
    TemperatureDifference,
    PerTemperature,
    Energy,
    EnergyPerArea,
    Load,
    Capacity,
    ElectricPowerDensity,
    Transmittance,
    Conductance,
    Conductivity,
    Density,
    SpecificHeat,
    AirFlow,
    AirFlowHourly,
    FlowPerArea,
    FlowPerAreaHourly,
    WaterFlow,
    MassFlow,
    Pressure,
    PeoplePerArea,
    Mass,
    Emissions,
    EmissionFactor,
    Speed,
    PerSpeed,
    PerSpeedSquared,
}

/// 🧾️ One row of the table: `SI = (IP - ip_zero) * si_per_ip`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Unit {
    pub id: &'static str,
    pub si: &'static str,
    pub ip: &'static str,
    pub si_per_ip: f64,
    pub ip_zero: f64,
}

const fn row(id: &'static str, si: &'static str, ip: &'static str, si_per_ip: f64, ip_zero: f64) -> Unit {
    Unit { id, si, ip, si_per_ip, ip_zero }
}

/// ⚖️ The one table of display units.
#[rustfmt::skip]
pub const UNITS: [Unit; 35] = [
    row("length", "m", "ft", 0.3048, 0.0),
    row("thickness", "m", "in", 0.0254, 0.0),
    row("millimetre", "mm", "in", 25.4, 0.0),
    row("area", "m²", "ft²", 0.09290304, 0.0),
    row("leakageArea", "m²", "in²", 0.00064516, 0.0),
    row("squareCentimetre", "cm²", "in²", 6.4516, 0.0),
    row("volume", "m³", "ft³", 0.028316846592, 0.0),
    row("litre", "L", "gal", 3.785411784, 0.0),
    row("temperature", "°C", "°F", 0.5555555555555556, 32.0),
    row("temperatureDifference", "K", "°F", 0.5555555555555556, 0.0),
    row("perTemperature", "1/K", "1/°F", 1.8, 0.0),
    row("energy", "kWh", "kBtu", 0.2930710701722222, 0.0),
    row("energyPerArea", "kWh/m²", "kBtu/ft²", 3.154590745063049, 0.0),
    row("load", "kW", "kBtu/h", 0.2930710701722222, 0.0),
    row("capacity", "W", "Btu/h", 0.2930710701722222, 0.0),
    row("electricPowerDensity", "W/m²", "W/ft²", 10.763910416709722, 0.0),
    row("transmittance", "W/(m²·K)", "Btu/(h·ft²·°F)", 5.678263341113488, 0.0),
    row("conductance", "W/K", "Btu/(h·°F)", 0.52752792631, 0.0),
    row("conductivity", "W/(m·K)", "Btu·in/(h·ft²·°F)", 0.1442278888642826, 0.0),
    row("density", "kg/m³", "lb/ft³", 16.018463373960138, 0.0),
    row("specificHeat", "J/(kg·K)", "Btu/(lb·°F)", 4186.8, 0.0),
    row("airFlow", "m³/s", "cfm", 0.0004719474432, 0.0),
    row("airFlowHourly", "m³/h", "cfm", 1.69901079552, 0.0),
    row("flowPerArea", "m³/(s·m²)", "cfm/ft²", 0.00508, 0.0),
    row("flowPerAreaHourly", "m³/(h·m²)", "cfm/ft²", 18.288, 0.0),
    row("waterFlow", "L/s", "gpm", 0.0630901964, 0.0),
    row("massFlow", "kg/s", "lb/h", 0.00012599788055555556, 0.0),
    row("pressure", "Pa", "inH₂O", 249.08891, 0.0),
    row("peoplePerArea", "1/m²", "1/(1000 ft²)", 0.010763910416709722, 0.0),
    row("mass", "kg", "lb", 0.45359237, 0.0),
    row("emissions", "kg CO2e", "lb CO2e", 0.45359237, 0.0),
    row("emissionFactor", "g CO2e/kWh", "lb CO2e/MWh", 0.45359237, 0.0),
    row("speed", "m/s", "mph", 0.44704, 0.0),
    row("perSpeed", "s/m", "1/mph", 2.2369362920544025, 0.0),
    row("perSpeedSquared", "s²/m²", "1/mph²", 5.0038839747100985, 0.0),
];

/// 🔌️ Catalogue fields whose watts and kilowatt-hours are electric and keep their SI unit in IP, as US practice does.
const ELECTRIC_FIELDS: [&str; 3] = ["maxchargew", "maxdischargew", "capacitykwh"];

fn plain(value: f64, digits: usize) -> String {
    format!("{value:.*e}", digits - 1).parse::<f64>().map_or_else(|_| value.to_string(), |rounded| rounded.to_string())
}

/// ✂️ `text` with every number of a `x,y,z; …` list passed through `convert`, separators normalized.
fn each_number(text: &str, convert: impl Fn(f64) -> String) -> String {
    let one = |part: &str| part.trim().parse::<f64>().ok().filter(|value| value.is_finite()).map_or_else(|| part.trim().to_string(), &convert);
    text.split(';').map(|group| group.split(',').map(one).collect::<Vec<_>>().join(",")).collect::<Vec<_>>().join("; ")
}

impl UnitSystem {
    pub const ALL: [Self; 2] = [Self::Si, Self::Ip];

    pub fn id(self) -> &'static str {
        match self {
            Self::Si => "si",
            Self::Ip => "ip",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|system| system.id() == id)
    }

    pub fn label(self, locale: Locale) -> &'static str {
        match (self, locale) {
            (Self::Si, Locale::En) => "SI (metric)",
            (Self::Si, Locale::De) => "SI (metrisch)",
            (Self::Ip, Locale::En) => "IP (inch-pound)",
            (Self::Ip, Locale::De) => "IP (Zoll-Pfund)",
        }
    }

    /// ⚠️ What stays SI although this system shows and reads IP, `None` in SI, where nothing is mixed.
    pub fn notice(self, locale: Locale) -> Option<&'static str> {
        (self == Self::Ip).then_some(match locale {
            Locale::En => "Messages and command forms stay in SI units.",
            Locale::De => "Meldungen und Befehlsformulare bleiben in SI-Einheiten.",
        })
    }

    pub fn symbol(self, dimension: Dimension) -> &'static str {
        match self {
            Self::Si => dimension.unit().si,
            Self::Ip => dimension.unit().ip,
        }
    }

    /// 👁️ An SI figure as a number in this system.
    pub fn convert(self, dimension: Dimension, si: f64) -> f64 {
        let unit = dimension.unit();
        match self {
            Self::Si => si,
            Self::Ip => si / unit.si_per_ip + unit.ip_zero,
        }
    }

    /// ↩️ A number of this system back in SI.
    pub fn to_si(self, dimension: Dimension, value: f64) -> f64 {
        let unit = dimension.unit();
        match self {
            Self::Si => value,
            Self::Ip => (value - unit.ip_zero) * unit.si_per_ip,
        }
    }

    /// 🔤️ The text of an input holding `si`: every digit in SI, seven significant digits in IP. A `x,y,z; …`
    /// list converts number by number.
    pub fn shown(self, dimension: Dimension, si: &str) -> String {
        match self {
            Self::Si => si.to_string(),
            Self::Ip => each_number(si, |value| plain(self.convert(dimension, value), 7)),
        }
    }

    /// ⌨️ The SI text a typed input stands for. `held` is the SI text the input was filled from: typing back what
    /// is shown answers `held` itself, so committing an untouched field never drifts the model. Text that is no
    /// number stays as typed, for the field's own refusal.
    pub fn entered(self, dimension: Dimension, typed: &str, held: &str) -> String {
        match self {
            Self::Si => typed.to_string(),
            Self::Ip if typed.trim().is_empty() => String::new(),
            Self::Ip if !held.is_empty() && typed.trim() == self.shown(dimension, held) => held.to_string(),
            Self::Ip => each_number(typed, |value| plain(self.to_si(dimension, value), 15)),
        }
    }

    /// 🪜️ The step of an input, the power of ten below the SI step converted.
    pub fn step(self, dimension: Dimension, si_step: f64) -> f64 {
        match self {
            Self::Si => si_step,
            Self::Ip => 10f64.powi((si_step / dimension.unit().si_per_ip).log10().floor() as i32),
        }
    }
}

impl Dimension {
    pub const ALL: [Self; 35] = [
        Self::Length,
        Self::Thickness,
        Self::Millimetre,
        Self::Area,
        Self::LeakageArea,
        Self::SquareCentimetre,
        Self::Volume,
        Self::Litre,
        Self::Temperature,
        Self::TemperatureDifference,
        Self::PerTemperature,
        Self::Energy,
        Self::EnergyPerArea,
        Self::Load,
        Self::Capacity,
        Self::ElectricPowerDensity,
        Self::Transmittance,
        Self::Conductance,
        Self::Conductivity,
        Self::Density,
        Self::SpecificHeat,
        Self::AirFlow,
        Self::AirFlowHourly,
        Self::FlowPerArea,
        Self::FlowPerAreaHourly,
        Self::WaterFlow,
        Self::MassFlow,
        Self::Pressure,
        Self::PeoplePerArea,
        Self::Mass,
        Self::Emissions,
        Self::EmissionFactor,
        Self::Speed,
        Self::PerSpeed,
        Self::PerSpeedSquared,
    ];

    pub fn unit(self) -> &'static Unit {
        &UNITS[self as usize]
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|dimension| dimension.unit().id == id)
    }

    /// 🔎️ The quantity of a catalogue field from the SI unit its schema annotation shows (`x-semio-ui` `unit` or
    /// `displayUnit`); `None` keeps the field as it is: no IP counterpart, or an electric figure.
    pub fn of_field(shown_unit: &str, field: &str) -> Option<Self> {
        let field = field.replace('_', "").to_ascii_lowercase();
        if ELECTRIC_FIELDS.iter().any(|electric| field.ends_with(electric)) {
            return None;
        }
        Self::ALL.into_iter().find(|dimension| dimension.unit().si == shown_unit)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
