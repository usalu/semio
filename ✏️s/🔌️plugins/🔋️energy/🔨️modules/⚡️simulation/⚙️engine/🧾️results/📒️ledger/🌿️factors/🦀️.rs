//! 🌿️ Primary energy and emission factors. They depend on country and year, so none is assumed: each is
//! entered by the user or taken from a preset that names the text it was read from.
//!
//! 🔗️ https://www.gesetze-im-internet.de/geg/anlage_4.html
//! 🔗️ https://www.gesetze-im-internet.de/geg/anlage_9.html
//! 🔗️ https://github.com/NREL/EnergyPlus/blob/v25.2.0/src/EnergyPlus/OutputReportTabular.cc#L2814-L2827

use super::Carrier;

/// 🧱️ The carriers a factor can be given for: everything supplied to the building.
pub const FACTOR_CARRIERS: [Carrier; 7] = [Carrier::Electricity, Carrier::NaturalGas, Carrier::DistrictHeating, Carrier::DistrictCooling, Carrier::OtherFuel, Carrier::IdealHeating, Carrier::IdealCooling];

/// 🧱️ The most bytes the text form of a factor set may occupy.
pub const FACTORS_BYTES: usize = 1_024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FactorKind {
    /// 🛢️ Primary (source) energy in kWh per supplied kWh.
    PrimaryEnergy,
    /// 🏭️ Greenhouse gas in g CO2 equivalent per supplied kWh.
    Emission,
}

impl FactorKind {
    pub const ALL: [Self; 2] = [Self::PrimaryEnergy, Self::Emission];

    pub fn id(self) -> &'static str {
        match self {
            Self::PrimaryEnergy => "primary",
            Self::Emission => "emission",
        }
    }
}

/// 📚️ Where a factor comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FactorSource {
    Entered,
    /// ⚖️ Gebäudemodernisierungsgesetz, formerly GEG, Anlage 4: the non-renewable share of primary energy.
    GmodgAnnex4,
    /// ⚖️ Gebäudemodernisierungsgesetz, Anlage 9 Nummer 3: greenhouse gas emission factors.
    GmodgAnnex9,
    /// 🏛️ The default source energy factors of EnergyPlus 25.2.0.
    EnergyPlus,
}

impl FactorSource {
    pub const PRESETS: [Self; 3] = [Self::GmodgAnnex4, Self::GmodgAnnex9, Self::EnergyPlus];

    pub fn id(self) -> &'static str {
        match self {
            Self::Entered => "entered",
            Self::GmodgAnnex4 => "gmodg4",
            Self::GmodgAnnex9 => "gmodg9",
            Self::EnergyPlus => "energyplus",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        [Self::Entered, Self::GmodgAnnex4, Self::GmodgAnnex9, Self::EnergyPlus].into_iter().find(|source| source.id() == id)
    }

    pub fn kind(self) -> Option<FactorKind> {
        match self {
            Self::Entered => None,
            Self::GmodgAnnex4 | Self::EnergyPlus => Some(FactorKind::PrimaryEnergy),
            Self::GmodgAnnex9 => Some(FactorKind::Emission),
        }
    }

    /// 🔢️ The factors the source text states for the carriers it covers. A carrier it does not state, and
    /// both ideal loads, are not listed.
    pub fn values(self) -> &'static [(Carrier, f64)] {
        match self {
            Self::Entered => &[],
            Self::GmodgAnnex4 => &[(Carrier::Electricity, 1.8), (Carrier::NaturalGas, 1.1)],
            Self::GmodgAnnex9 => &[(Carrier::Electricity, 560.0), (Carrier::NaturalGas, 240.0)],
            Self::EnergyPlus => &[(Carrier::Electricity, 3.167), (Carrier::NaturalGas, 1.084), (Carrier::DistrictHeating, 1.084 / 0.3), (Carrier::DistrictCooling, 3.167 / 3.0), (Carrier::OtherFuel, 1.0)],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Factor {
    pub value: f64,
    pub source: FactorSource,
}

/// 🌿️ Both factor sets of a run's evaluation; an absent factor is not set.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Factors {
    table: [[Option<Factor>; FACTOR_CARRIERS.len()]; 2],
}

impl Factors {
    pub fn get(&self, kind: FactorKind, carrier: Carrier) -> Option<Factor> {
        FACTOR_CARRIERS.iter().position(|candidate| *candidate == carrier).and_then(|index| self.table[kind as usize][index])
    }

    /// ✏️ Sets or clears one factor; a value that is already there keeps its source.
    pub fn set(&mut self, kind: FactorKind, carrier: Carrier, value: Option<f64>) {
        if let Some(index) = FACTOR_CARRIERS.iter().position(|candidate| *candidate == carrier) {
            if self.table[kind as usize][index].map(|factor| factor.value) != value {
                self.table[kind as usize][index] = value.map(|value| Factor { value, source: FactorSource::Entered });
            }
        }
    }

    /// 📚️ Takes a preset: its factors replace those of its carriers, and factors of another preset of the
    /// same kind are cleared so that two definitions are never mixed. Entered factors stay.
    pub fn with_preset(mut self, preset: FactorSource) -> Self {
        let Some(kind) = preset.kind() else { return self };
        for (index, carrier) in FACTOR_CARRIERS.iter().enumerate() {
            let stated = preset.values().iter().find(|(candidate, _)| candidate == carrier).map(|(_, value)| Factor { value: *value, source: preset });
            let entry = &mut self.table[kind as usize][index];
            if stated.is_some() || entry.is_some_and(|factor| factor.source != FactorSource::Entered) {
                *entry = stated;
            }
        }
        self
    }

    /// 🧾️ `kind.carrier=value@source` entries joined by `;`, carriers numbered as in [`FACTOR_CARRIERS`].
    pub fn to_text(&self) -> String {
        let mut entries = Vec::new();
        for kind in FactorKind::ALL {
            for (index, factor) in self.table[kind as usize].iter().enumerate() {
                if let Some(factor) = factor {
                    entries.push(format!("{}.{index}={}@{}", kind.id(), factor.value, factor.source.id()));
                }
            }
        }
        entries.join(";")
    }

    /// 📖️ `None` when the text is not a factor set: unknown entries or values that are negative or not finite.
    pub fn from_text(text: &str) -> Option<Self> {
        let mut factors = Self::default();
        if text.len() > FACTORS_BYTES {
            return None;
        }
        for entry in text.split(';').filter(|entry| !entry.is_empty()) {
            let (key, rest) = entry.split_once('=')?;
            let (value, source) = rest.split_once('@')?;
            let (kind, index) = key.split_once('.')?;
            let kind = FactorKind::ALL.into_iter().find(|candidate| candidate.id() == kind)?;
            let value = value.parse::<f64>().ok().filter(|value| value.is_finite() && *value >= 0.0)?;
            *factors.table[kind as usize].get_mut(index.parse::<usize>().ok()?)? = Some(Factor { value, source: FactorSource::from_id(source)? });
        }
        Some(factors)
    }
}
