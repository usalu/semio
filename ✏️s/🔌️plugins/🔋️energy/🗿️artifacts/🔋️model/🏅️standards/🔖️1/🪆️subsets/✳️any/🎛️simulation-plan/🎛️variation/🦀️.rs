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

    fn target_rows(self, model: &Model) -> impl Iterator<Item = (EntityId, Option<&str>)> {
        let materials = if self.needs_target() { model.materials.as_slice() } else { &[] };
        let windows = if matches!(self, Self::WindowUValue | Self::WindowShgc) { model.fenestrations.as_slice() } else { &[] };
        let infiltration = if self == Self::InfiltrationRate { model.infiltrations.as_slice() } else { &[] };
        let lighting = if self == Self::LightingPower { model.lighting.as_slice() } else { &[] };
        let equipment = if self == Self::EquipmentPower { model.equipment.as_slice() } else { &[] };
        materials.iter().map(|row| (row.id, Some(row.name.as_str())))
            .chain(windows.iter().map(|row| (row.id, Some(row.name.as_str()))))
            .chain(infiltration.iter().map(|row| (row.id, None)))
            .chain(lighting.iter().map(|row| (row.id, None)))
            .chain(equipment.iter().map(|row| (row.id, None)))
    }

    /// 🎯️ The entities of `model` this parameter can address, as `(id, name)`; unnamed entities show their id.
    pub fn targets(self, model: &Model) -> Vec<(EntityId, String)> {
        self.target_rows(model).map(|(id, name)| (id, name.map_or_else(|| format!("#{}", id.0), str::to_owned))).collect()
    }

    /// 🎯️ Requires the choice of a particular material before varying its properties.
    pub fn needs_target(self) -> bool {
        matches!(self, Self::MaterialThickness | Self::MaterialConductivity)
    }

}


/// 🎯️ The real targets a variation may address, including whether each write is ineffective.
pub trait VariationCatalog {
    fn for_each_target(&self, parameter: Parameter, visit: &mut dyn FnMut(EntityId, Option<&str>, bool));
}

/// 🌬️ Whether an infiltration method accepts an air-change setting.
pub fn infiltration_accepts_ach(method: &InfiltrationMethod) -> bool { matches!(method, InfiltrationMethod::ScheduledAch) }

impl VariationCatalog for Model {
    fn for_each_target(&self, parameter: Parameter, visit: &mut dyn FnMut(EntityId, Option<&str>, bool)) {
        match parameter {
            Parameter::MaterialThickness | Parameter::MaterialConductivity => for row in &self.materials { visit(row.id, Some(&row.name), false); },
            Parameter::WindowUValue | Parameter::WindowShgc => for row in &self.fenestrations { visit(row.id, Some(&row.name), row.glazing_construction_id.is_some()); },
            Parameter::InfiltrationRate => for row in &self.infiltrations { visit(row.id, None, !infiltration_accepts_ach(&row.method)); },
            Parameter::LightingPower => for row in &self.lighting { visit(row.id, None, false); },
            Parameter::EquipmentPower => for row in &self.equipment { visit(row.id, None, false); },
            Parameter::NorthAxis => {},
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

fn targets_overlap(first: Option<EntityId>, second: Option<EntityId>) -> bool {
    first.is_none() || second.is_none() || first == second
}

/// ✅️ Checks the numerical domain, target shape and distinct writes of a prepared run.
pub(crate) fn settings_admissible(settings: &[Setting]) -> bool {
    settings.iter().enumerate().all(|(index, setting)| {
        let parameter = setting.parameter;
        parameter.admits(setting.value)
            && (parameter != Parameter::NorthAxis || setting.target.is_none())
            && (!parameter.needs_target() || setting.target.is_some())
            && !settings[..index].iter().any(|earlier| earlier.parameter == parameter && targets_overlap(earlier.target, setting.target))
    })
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
pub fn validate(axes: &[Axis], catalog: &impl VariationCatalog) -> Vec<SpecFault> {
    let mut faults = Vec::new();
    if axes.is_empty() || axes.len() > MAXIMUM_AXES {
        faults.push(SpecFault { axis: None, reason: SpecReason::AxisCount });
    }
    for (index, axis) in axes.iter().enumerate() {
        let mut fault = |reason| faults.push(SpecFault { axis: Some(index), reason });
        let parameter = axis.parameter;
        if axes[..index].iter().any(|earlier| earlier.parameter == parameter && targets_overlap(earlier.target, axis.target)) {
            fault(SpecReason::DuplicateAxis);
        }
        let (mut any, mut matched, mut ineffective) = (false, false, false);
        catalog.for_each_target(parameter, &mut |id, _, no_effect| {
            any = true;
            if axis.target.is_none_or(|target| target == id) { matched = true; ineffective |= no_effect; }
        });
        match axis.target {
            _ if parameter != Parameter::NorthAxis && !any => fault(SpecReason::NothingToVary),
            None if parameter.needs_target() => fault(SpecReason::TargetRequired),
            Some(_) if !matched => fault(SpecReason::UnknownTarget),
            _ if ineffective => fault(SpecReason::Ineffective),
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

/// ⚠️ The captured model cannot realize an admitted setting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaptureSettingRefusal {
    TargetMissing,
    Ineffective,
}

/// ⏳️ Applies a frozen variation to the private model one row at a time.
#[derive(Default)]
pub struct CaptureSettingCursor {
    axis: usize,
    row: usize,
    applied: bool,
}

impl CaptureSettingCursor {
    pub fn pending(&self, settings: &[Option<Setting>; MAXIMUM_AXES]) -> bool {
        settings.get(self.axis).is_some_and(Option::is_some)
    }

    pub fn step(&mut self, model: &mut Model, settings: &[Option<Setting>; MAXIMUM_AXES]) -> Result<(), CaptureSettingRefusal> {
        let Some(setting) = settings.get(self.axis).copied().flatten() else { return Ok(()); };
        match apply_capture_row(model, setting, self.row) {
            CaptureRow::Ineffective => return Err(CaptureSettingRefusal::Ineffective),
            CaptureRow::End if !self.applied => return Err(CaptureSettingRefusal::TargetMissing),
            CaptureRow::End => self.next_axis(),
            CaptureRow::Applied if setting.target.is_some() || setting.parameter == Parameter::NorthAxis => self.next_axis(),
            CaptureRow::Applied => {
                self.applied = true;
                self.row += 1;
            }
            CaptureRow::Other => self.row += 1,
        }
        Ok(())
    }

    fn next_axis(&mut self) {
        self.axis += 1;
        self.row = 0;
        self.applied = false;
    }
}

enum CaptureRow { End, Other, Applied, Ineffective }

fn apply_capture_row(model: &mut Model, setting: Setting, row: usize) -> CaptureRow {
    match setting.parameter {
        Parameter::MaterialThickness => write_row(model.materials.get_mut(row), setting, |row| row.id, |row| Some(&mut row.thickness_m)),
        Parameter::MaterialConductivity => write_row(model.materials.get_mut(row), setting, |row| row.id, |row| Some(&mut row.conductivity_w_m_k)),
        Parameter::WindowUValue => write_row(model.fenestrations.get_mut(row), setting, |row| row.id, |row| row.glazing_construction_id.is_none().then_some(&mut row.u_value_w_m2k)),
        Parameter::WindowShgc => write_row(model.fenestrations.get_mut(row), setting, |row| row.id, |row| row.glazing_construction_id.is_none().then_some(&mut row.shgc)),
        Parameter::InfiltrationRate => write_row(model.infiltrations.get_mut(row), setting, |row| row.id, |row| matches!(row.method, InfiltrationMethod::ScheduledAch).then_some(&mut row.design_flow_ach)),
        Parameter::LightingPower => write_row(model.lighting.get_mut(row), setting, |row| row.id, |row| Some(&mut row.watts_per_area)),
        Parameter::EquipmentPower => write_row(model.equipment.get_mut(row), setting, |row| row.id, |row| Some(&mut row.watts_per_area)),
        Parameter::NorthAxis => {
            if setting.target.is_some() { return CaptureRow::Ineffective; }
            model.site.north_axis_deg = setting.value;
            CaptureRow::Applied
        }
    }
}

fn write_row<T>(row: Option<&mut T>, setting: Setting, id: impl FnOnce(&T) -> EntityId, field: impl FnOnce(&mut T) -> Option<&mut f64>) -> CaptureRow {
    let Some(row) = row else { return CaptureRow::End; };
    if setting.target.is_some_and(|target| target != id(row)) { return CaptureRow::Other; }
    let Some(value) = field(row) else { return CaptureRow::Ineffective; };
    *value = setting.value;
    CaptureRow::Applied
}

/// 🏷️ A run's name in the comparison, e.g. `Layer thickness Insulation 0.2 m · Window U-value 1.1 W/(m²·K)`.
/// Colons and semicolons of entity names are replaced, the kept-runs text reserves them.
fn target_label(catalog: &impl VariationCatalog, parameter: Parameter, target: EntityId) -> Option<String> {
    let mut name = None;
    catalog.for_each_target(parameter, &mut |id, label, _| if id == target && name.is_none() {
        name = Some(label.map_or_else(|| format!("#{}", id.0), |label| label.replace([':', ';'], " ")));
    });
    name
}

fn label_with(settings: &[Setting], locale: Locale, mut lookup: impl FnMut(Parameter, EntityId) -> Option<String>) -> String {
    if settings.is_empty() { return match locale { Locale::En => "Baseline", Locale::De => "Ausgangsvariante" }.to_string(); }
    settings.iter().map(|setting| {
        let name = setting.target.and_then(|target| lookup(setting.parameter, target)).map(|name| format!(" {name}")).unwrap_or_default();
        let value = setting.value.to_string();
        let value = if locale == Locale::De { value.replace('.', ",") } else { value };
        format!("{}{name} {value} {}", setting.parameter.label(locale), setting.parameter.unit()).trim_end().to_string()
    }).collect::<Vec<_>>().join(" · ")
}

/// 🏷️ The saved target names and values of one variation.
pub fn variation_label(catalog: &impl VariationCatalog, settings: &[Setting], locale: Locale) -> String {
    label_with(settings, locale, |parameter, target| target_label(catalog, parameter, target))
}

/// 🏷️ Labels a bounded plan, resolving each distinct target only once.
pub fn variation_labels(catalog: &impl VariationCatalog, plan: &[Vec<Setting>], locale: Locale) -> Vec<String> {
    let mut names: Vec<(Parameter, EntityId, Option<String>)> = Vec::new();
    plan.iter().map(|settings| label_with(settings, locale, |parameter, target| {
        if let Some((_, _, name)) = names.iter().find(|(p, id, _)| *p == parameter && *id == target) { return name.clone(); }
        let name = target_label(catalog, parameter, target);
        names.push((parameter, target, name.clone()));
        name
    })).collect()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
