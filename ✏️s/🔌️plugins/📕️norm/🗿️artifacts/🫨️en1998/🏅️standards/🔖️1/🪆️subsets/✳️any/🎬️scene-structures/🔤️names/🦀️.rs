//! 🔤️ English and German names of the choices the drawing writes out, the same words as in the form.

use model::{BearingDevice, DiaphragmMaterial, ImposedCategory};

/// 🏋️ Category of a variable action.
pub const fn category(value: ImposedCategory) -> (&'static str, &'static str) {
    match value {
        ImposedCategory::A => ("Residential (A)", "Wohnen (A)"),
        ImposedCategory::B => ("Office (B)", "Büro (B)"),
        ImposedCategory::C => ("Congregation (C)", "Versammlung (C)"),
        ImposedCategory::D => ("Retail (D)", "Verkauf (D)"),
        ImposedCategory::E => ("Storage (E)", "Lager (E)"),
        ImposedCategory::F => ("Traffic (F)", "Verkehr (F)"),
        ImposedCategory::G => ("Vehicles (G)", "Fahrzeuge (G)"),
        ImposedCategory::H => ("Roofs (H)", "Dächer (H)"),
        ImposedCategory::Snow => ("Snow", "Schnee"),
        ImposedCategory::Wind => ("Wind", "Wind"),
        ImposedCategory::TrafficNormal => ("Bridge: normal traffic or footbridge", "Brücke: normaler Verkehr oder Fußgängerbrücke"),
        ImposedCategory::TrafficRoadSevere => ("Road bridge: severe traffic", "Straßenbrücke: starker Verkehr"),
        ImposedCategory::TrafficRail => ("Railway bridge", "Eisenbahnbrücke"),
    }
}

/// 🛞️ Kind of a bridge bearing.
pub const fn device(value: BearingDevice) -> (&'static str, &'static str) {
    match value {
        BearingDevice::Fixed => ("fixed", "fest"),
        BearingDevice::Elastomeric => ("elastomeric", "Elastomer"),
        BearingDevice::Sliding => ("sliding", "gleitend"),
        BearingDevice::Isolator => ("isolator", "Isolator"),
    }
}

/// 🧱️ Material of a diaphragm.
pub const fn diaphragm_material(value: DiaphragmMaterial) -> (&'static str, &'static str) {
    match value {
        DiaphragmMaterial::Concrete => ("Concrete", "Beton"),
        DiaphragmMaterial::Timber => ("Timber", "Holz"),
        DiaphragmMaterial::SteelDeck => ("Steel deck", "Stahlprofiltafel"),
    }
}
