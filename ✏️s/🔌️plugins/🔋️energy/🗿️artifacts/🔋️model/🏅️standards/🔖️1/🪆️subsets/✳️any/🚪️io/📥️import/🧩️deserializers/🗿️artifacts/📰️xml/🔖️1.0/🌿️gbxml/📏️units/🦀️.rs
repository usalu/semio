//! 📏️ gbXML quantities to SI: every factor of a unit the importer accepts.
//!
//! @see https://www.gbxml.org/schema_doc/7.03/GreenBuildingXML_Ver7.03.html

/// 🧮️ A dimension whose gbXML unit names have a factor to the SI unit of the model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quantity {
    Length,
    Area,
    Volume,
    Conductivity,
    Density,
    SpecificHeat,
    Resistance,
    Transmittance,
    PowerPerArea,
    Flow,
    FlowPerArea,
}

const FOOT: f64 = 0.3048;
const CUBIC_FOOT_PER_MINUTE: f64 = 0.000_471_947_443_2;
const BTU_PER_HOUR: f64 = 0.293_071_070_2;

/// 🔢️ The factor from `unit` to SI, `None` for a unit this quantity does not have.
pub fn factor(quantity: Quantity, unit: &str) -> Option<f64> {
    let unit = unit.to_ascii_lowercase();
    Some(match (quantity, unit.as_str()) {
        (Quantity::Length, "meters") => 1.0,
        (Quantity::Length, "kilometers") => 1_000.0,
        (Quantity::Length, "centimeters") => 0.01,
        (Quantity::Length, "millimeters") => 0.001,
        (Quantity::Length, "feet") => FOOT,
        (Quantity::Length, "inches") => 0.0254,
        (Quantity::Length, "yards") => 0.9144,
        (Quantity::Length, "miles") => 1_609.344,
        (Quantity::Area, "squaremeters") => 1.0,
        (Quantity::Area, "squarefeet") => FOOT * FOOT,
        (Quantity::Area, "squarekilometers") => 1_000_000.0,
        (Quantity::Area, "squarecentimeters") => 0.000_1,
        (Quantity::Area, "squaremillimeters") => 0.000_001,
        (Quantity::Area, "squareinches") => 0.000_645_16,
        (Quantity::Area, "squareyards") => 0.836_127_36,
        (Quantity::Area, "squaremiles") => 2_589_988.110_336,
        (Quantity::Volume, "cubicmeters") => 1.0,
        (Quantity::Volume, "cubicfeet") => FOOT * FOOT * FOOT,
        (Quantity::Volume, "cubiccentimeters") => 0.000_001,
        (Quantity::Volume, "cubicinches") => 0.000_016_387_064,
        (Quantity::Volume, "cubicyards") => 0.764_554_857_984,
        (Quantity::Volume, "cubicmillimeters") => 0.000_000_001,
        (Quantity::Volume, "cubickilometers") => 1_000_000_000.0,
        (Quantity::Volume, "cubicmiles") => 4_168_181_825.440_579_6,
        (Quantity::Conductivity, "wpermeterk") => 1.0,
        (Quantity::Conductivity, "wpercmc") => 100.0,
        (Quantity::Conductivity, "btuperhourftf") => BTU_PER_HOUR / FOOT * 1.8,
        (Quantity::Density, "kgpercubicm") => 1.0,
        (Quantity::Density, "gramspercubiccm") => 1_000.0,
        (Quantity::Density, "lbspercubicft") => 16.018_463_373_96,
        (Quantity::Density, "lbspercubicin") => 27_679.904_710_191,
        (Quantity::SpecificHeat, "jperkgk") => 1.0,
        (Quantity::SpecificHeat, "btuperlbf") => 4_186.8,
        (Quantity::Resistance, "squaremeterkperw") => 1.0,
        (Quantity::Resistance, "hrsquareftfperbtu") => 0.176_110_184,
        (Quantity::Transmittance, "wpersquaremeterk") => 1.0,
        (Quantity::Transmittance, "btuperhoursquareftf") => 5.678_263_341,
        (Quantity::PowerPerArea, "wattpersquaremeter") => 1.0,
        (Quantity::PowerPerArea, "wattpersquarefoot") => 1.0 / (FOOT * FOOT),
        (Quantity::Flow, "lpersec") => 0.001,
        (Quantity::Flow, "cubicmpersec") => 1.0,
        (Quantity::Flow, "cubicmperhr") => 1.0 / 3_600.0,
        (Quantity::Flow, "cfm") => CUBIC_FOOT_PER_MINUTE,
        (Quantity::Flow, "lpm") => 0.001 / 60.0,
        (Quantity::Flow, "gpm") => 0.003_785_411_784 / 60.0,
        (Quantity::Flow, "gph") => 0.003_785_411_784 / 3_600.0,
        (Quantity::FlowPerArea, "lpersecpersquarem") => 0.001,
        (Quantity::FlowPerArea, "cubicmpersecpersquarem") => 1.0,
        (Quantity::FlowPerArea, "cubicmperhourpersquarem") => 1.0 / 3_600.0,
        (Quantity::FlowPerArea, "cfmpersquarefoot") => CUBIC_FOOT_PER_MINUTE / (FOOT * FOOT),
        _ => return None,
    })
}

/// 🌡️ A temperature of `unit` in degrees Celsius.
pub fn celsius(value: f64, unit: &str) -> Option<f64> {
    match unit.to_ascii_uppercase().as_str() {
        "C" => Some(value),
        "F" => Some((value - 32.0) / 1.8),
        "K" => Some(value - 273.15),
        "R" => Some(value / 1.8 - 273.15),
        _ => None,
    }
}
