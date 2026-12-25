//! 🎛️ Parametric variations: which inputs of a run are varied, whether the choice is admissible, the runs it
//! expands to and how one run's settings change the captured numerical model. The document is never touched.

use crate::model::{EntityId, Model};
use semio_s_plugin_energy_engine_air_exchange::InfiltrationMethod;
use semio_ui_locale::Locale;

pub const MAXIMUM_AXES: usize = 3;
pub const MAXIMUM_VALUES: usize = 8;
/// 🧮️ Runs of one queue, the baseline included.
pub const MAXIMUM_RUNS: usize = 16;

/// 🎚️ A model input a parametric run may vary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Parameter {
    MaterialThickness,
    MaterialConductivity,
    WindowUValue,
    WindowShgc,
    NorthAxis,
    InfiltrationRate,
    LightingPower,
    EquipmentPower,
}

impl Parameter {
    pub const ALL: [Self; 8] = [Self::MaterialThickness, Self::MaterialConductivity, Self::WindowUValue, Self::WindowShgc, Self::NorthAxis, Self::InfiltrationRate, Self::LightingPower, Self::EquipmentPower];

    pub fn id(self) -> &'static str {
        match self {
            Self::MaterialThickness => "materialThickness",
            Self::MaterialConductivity => "materialConductivity",
            Self::WindowUValue => "windowUValue",
            Self::WindowShgc => "windowShgc",
            Self::NorthAxis => "northAxis",
            Self::InfiltrationRate => "infiltrationRate",
            Self::LightingPower => "lightingPower",
            Self::EquipmentPower => "equipmentPower",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|parameter| parameter.id() == id)
    }

    pub fn label(self, locale: Locale) -> &'static str {
        let (en, de) = match self {
            Self::MaterialThickness => ("Layer thickness", "Schichtdicke"),
            Self::MaterialConductivity => ("Conductivity", "Wärmeleitfähigkeit"),
            Self::WindowUValue => ("Window U-value", "Fenster-U-Wert"),
            Self::WindowShgc => ("Window solar heat gain coefficient", "Fenster-g-Wert"),
            Self::NorthAxis => ("Building rotation", "Gebäudedrehung"),
            Self::InfiltrationRate => ("Infiltration rate", "Infiltrationsrate"),
            Self::LightingPower => ("Lighting power", "Beleuchtungsleistung"),
            Self::EquipmentPower => ("Equipment power", "Geräteleistung"),
        };
        match locale {
            Locale::En => en,
            Locale::De => de,
        }
    }

    pub fn unit(self) -> &'static str {
        match self {
            Self::MaterialThickness => "m",
            Self::MaterialConductivity => "W/(m·K)",
            Self::WindowUValue => "W/(m²·K)",
            Self::WindowShgc => "",
            Self::NorthAxis => "°",
            Self::InfiltrationRate => "1/h",
            Self::LightingPower | Self::EquipmentPower => "W/m²",
        }
    }

    pub fn admits(self, value: f64) -> bool {
        value.is_finite()
            && match self {
                Self::MaterialThickness => value > 0.0 && value <= 2.0,
                Self::MaterialConductivity => value > 0.0 && value <= 500.0,
                Self::WindowUValue => value > 0.0 && value <= 10.0,
                Self::WindowShgc => (0.0..=1.0).contains(&value),
                Self::NorthAxis => (-360.0..=360.0).contains(&value),
                Self::InfiltrationRate => (0.0..=50.0).contains(&value),
                Self::LightingPower => (0.0..=200.0).contains(&value),
                Self::EquipmentPower => (0.0..=500.0).contains(&value),
            }
    }

    /// 🎯️ The entities of `model` this parameter can address, as `(id, name)`; unnamed entities show their id.
    pub fn targets(self, model: &Model) -> Vec<(EntityId, String)> {
        match self {
            Self::MaterialThickness | Self::MaterialConductivity => model.materials.iter().map(|material| (material.id, material.name.clone())).collect(),
            Self::WindowUValue | Self::WindowShgc => model.fenestrations.iter().map(|window| (window.id, window.name.clone())).collect(),
            Self::NorthAxis => Vec::new(),
            Self::InfiltrationRate => model.infiltrations.iter().map(|object| (object.id, format!("#{}", object.id.0))).collect(),
            Self::LightingPower => model.lighting.iter().map(|object| (object.id, format!("#{}", object.id.0))).collect(),
            Self::EquipmentPower => model.equipment.iter().map(|object| (object.id, format!("#{}", object.id.0))).collect(),
        }
    }

    fn needs_target(self) -> bool {
        matches!(self, Self::MaterialThickness | Self::MaterialConductivity)
    }

    /// 🕳️ Whether writing this parameter on `target` leaves the engine's input unchanged.
    fn ineffective(self, model: &Model, target: Option<EntityId>) -> bool {
        let addressed = |id: EntityId| target.is_none_or(|target| target == id);
        match self {
            Self::WindowUValue | Self::WindowShgc => model.fenestrations.iter().any(|window| addressed(window.id) && window.glazing_construction_id.is_some()),
            Self::InfiltrationRate => model.infiltrations.iter().any(|object| addressed(object.id) && !matches!(object.method, InfiltrationMethod::ScheduledAch)),
            _ => false,
        }
    }
}

/// ↔️ One varied input and its values; no target means every entity the parameter addresses.
#[derive(Clone, Debug, PartialEq)]
pub struct Axis {
    pub parameter: Parameter,
    pub target: Option<EntityId>,
    pub values: Vec<f64>,
}

/// 📌️ One value one run writes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Setting {
    pub parameter: Parameter,
    pub target: Option<EntityId>,
    pub value: f64,
}

/// 🚫️ Why a variation is not admissible; `axis` counts from zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpecReason {
    AxisCount,
    DuplicateAxis,
    TargetRequired,
    UnknownTarget,
    NothingToVary,
    Ineffective,
    ValueCount,
    ValueOutOfRange,
    DuplicateValue,
    RunCount,
    NotANumber,
}

impl SpecReason {
    pub fn code(self) -> &'static str {
        match self {
            Self::AxisCount => "axisCount",
            Self::DuplicateAxis => "duplicateAxis",
            Self::TargetRequired => "targetRequired",
            Self::UnknownTarget => "unknownTarget",
            Self::NothingToVary => "nothingToVary",
            Self::Ineffective => "ineffective",
            Self::ValueCount => "valueCount",
            Self::ValueOutOfRange => "valueOutOfRange",
            Self::DuplicateValue => "duplicateValue",
            Self::RunCount => "runCount",
            Self::NotANumber => "notANumber",
        }
    }

    pub fn message(self, locale: Locale) -> &'static str {
        let (en, de) = match self {
            Self::AxisCount => ("Choose one to three inputs to vary.", "Wähle eine bis drei Größen zum Variieren."),
            Self::DuplicateAxis => ("This input is already varied.", "Diese Größe wird bereits variiert."),
            Self::TargetRequired => ("Choose the material to vary.", "Wähle das zu variierende Material."),
            Self::UnknownTarget => ("The chosen element is not in the model.", "Das gewählte Element ist nicht im Modell."),
            Self::NothingToVary => ("The model has no element with this input.", "Das Modell hat kein Element mit dieser Größe."),
            Self::Ineffective => (
                "Changing this input would have no effect: the window takes its optics from a glazing construction, or the infiltration is not given in air changes.",
                "Diese Änderung hätte keine Wirkung: Das Fenster bezieht seine Werte aus einem Verglasungsaufbau, oder die Infiltration ist nicht als Luftwechsel angegeben.",
            ),
            Self::ValueCount => ("Enter one to eight values.", "Gib einen bis acht Werte ein."),
            Self::ValueOutOfRange => ("A value is outside the admissible range.", "Ein Wert liegt außerhalb des zulässigen Bereichs."),
            Self::DuplicateValue => ("A value is listed twice.", "Ein Wert ist doppelt angegeben."),
            Self::RunCount => ("These combinations exceed 16 runs.", "Diese Kombinationen überschreiten 16 Läufe."),
            Self::NotANumber => ("A value is not a number.", "Ein Wert ist keine Zahl."),
        };
        match locale {
            Locale::En => en,
            Locale::De => de,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpecFault {
    pub axis: Option<usize>,
    pub reason: SpecReason,
}

/// 🔢️ Values typed as a list separated by semicolons or spaces, decimal point or comma; `None` if one is no number.
pub fn parse_values(text: &str) -> Option<Vec<f64>> {
    text.split(|character: char| character == ';' || character.is_whitespace()).filter(|part| !part.is_empty()).map(|part| part.replace(',', ".").parse::<f64>().ok().filter(|value| value.is_finite())).collect()
}

/// 🧮️ Runs the axes expand to, the baseline included.
pub fn run_count(axes: &[Axis]) -> usize {
    axes.iter().fold(1_usize, |runs, axis| runs.saturating_mul(axis.values.len())).saturating_add(1)
}

/// ✅️ Every reason the axes are not admissible for `model`, in axis order; empty when they are.
pub fn validate(axes: &[Axis], model: &Model) -> Vec<SpecFault> {
    let mut faults = Vec::new();
    if axes.is_empty() || axes.len() > MAXIMUM_AXES {
        faults.push(SpecFault { axis: None, reason: SpecReason::AxisCount });
    }
    for (index, axis) in axes.iter().enumerate() {
        let mut fault = |reason| faults.push(SpecFault { axis: Some(index), reason });
        let parameter = axis.parameter;
        if axes[..index].iter().any(|earlier| earlier.parameter == parameter && (earlier.target == axis.target || earlier.target.is_none() || axis.target.is_none())) {
            fault(SpecReason::DuplicateAxis);
        }
        let targets = parameter.targets(model);
        match axis.target {
            _ if parameter != Parameter::NorthAxis && targets.is_empty() => fault(SpecReason::NothingToVary),
            None if parameter.needs_target() => fault(SpecReason::TargetRequired),
            Some(target) if !targets.iter().any(|(id, _)| *id == target) => fault(SpecReason::UnknownTarget),
            target if parameter.ineffective(model, target) => fault(SpecReason::Ineffective),
            _ => {}
        }
        if axis.values.is_empty() || axis.values.len() > MAXIMUM_VALUES {
            fault(SpecReason::ValueCount);
        }
        if axis.values.iter().any(|value| !parameter.admits(*value)) {
            fault(SpecReason::ValueOutOfRange);
        }
        if axis.values.iter().enumerate().any(|(at, value)| axis.values[..at].contains(value)) {
            fault(SpecReason::DuplicateValue);
        }
    }
    if run_count(axes) > MAXIMUM_RUNS {
        faults.push(SpecFault { axis: None, reason: SpecReason::RunCount });
    }
    faults
}

/// 🗂️ The run matrix of admissible axes: the baseline (no setting), then every combination, the last axis fastest.
pub fn expand(axes: &[Axis]) -> Vec<Vec<Setting>> {
    let combinations = axes.iter().fold(vec![Vec::new()], |rows, axis| {
        rows.iter()
            .flat_map(|row: &Vec<Setting>| {
                axis.values.iter().map(move |value| {
                    let mut next = row.clone();
                    next.push(Setting { parameter: axis.parameter, target: axis.target, value: *value });
                    next
                })
            })
            .collect()
    });
    std::iter::once(Vec::new()).chain(combinations).collect()
}

/// ✍️ Writes one run's settings into its private copy of the model.
pub fn apply(model: &mut Model, settings: &[Setting]) {
    for setting in settings {
        let Setting { parameter, target, value } = *setting;
        let addressed = |id: EntityId| target.is_none_or(|target| target == id);
        match parameter {
            Parameter::MaterialThickness => model.materials.iter_mut().filter(|material| addressed(material.id)).for_each(|material| material.thickness_m = value),
            Parameter::MaterialConductivity => model.materials.iter_mut().filter(|material| addressed(material.id)).for_each(|material| material.conductivity_w_m_k = value),
            Parameter::WindowUValue => model.fenestrations.iter_mut().filter(|window| addressed(window.id)).for_each(|window| window.u_value_w_m2k = value),
            Parameter::WindowShgc => model.fenestrations.iter_mut().filter(|window| addressed(window.id)).for_each(|window| window.shgc = value),
            Parameter::NorthAxis => model.site.north_axis_deg = value,
            Parameter::InfiltrationRate => model.infiltrations.iter_mut().filter(|object| addressed(object.id)).for_each(|object| object.design_flow_ach = value),
            Parameter::LightingPower => model.lighting.iter_mut().filter(|object| addressed(object.id)).for_each(|object| object.watts_per_area = value),
            Parameter::EquipmentPower => model.equipment.iter_mut().filter(|object| addressed(object.id)).for_each(|object| object.watts_per_area = value),
        }
    }
}

/// 🏷️ A run's name in the comparison, e.g. `Layer thickness Insulation 0.2 m · Window U-value 1.1 W/(m²·K)`.
/// Colons and semicolons of entity names are replaced, the kept-runs text reserves them.
pub fn variation_label(model: &Model, settings: &[Setting], locale: Locale) -> String {
    if settings.is_empty() {
        return match locale {
            Locale::En => "Baseline".to_string(),
            Locale::De => "Ausgangsvariante".to_string(),
        };
    }
    settings
        .iter()
        .map(|setting| {
            let name = setting.target.and_then(|target| setting.parameter.targets(model).into_iter().find(|(id, _)| *id == target)).map(|(_, name)| format!(" {}", name.replace([':', ';'], " ")));
            let value = setting.value.to_string();
            let value = if locale == Locale::De { value.replace('.', ",") } else { value };
            format!("{}{} {value} {}", setting.parameter.label(locale), name.unwrap_or_default(), setting.parameter.unit()).trim_end().to_string()
        })
        .collect::<Vec<_>>()
        .join(" · ")
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
