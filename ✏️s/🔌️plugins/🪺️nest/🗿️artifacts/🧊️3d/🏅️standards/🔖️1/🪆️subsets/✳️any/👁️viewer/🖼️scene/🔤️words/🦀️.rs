//! 🔤️ The English and German words of broken rules and rule values.

use crate::schema::snapshot::{Objective3d, Orientation3d};
use semio_ui_locale::Locale;

/// 🚨️ One broken rule in words, by its engine identifier.
pub fn violation(kind: &str, locale: Locale) -> String {
    let (en, de) = match kind {
        "overlap" => ("Parts overlap", "Teile überlappen"),
        "spacing" => ("Parts are too close", "Teile liegen zu dicht"),
        "outside-stock" => ("Outside the container", "Außerhalb des Behälters"),
        "rotation" => ("Orientation not allowed", "Ausrichtung nicht erlaubt"),
        "stock-not-allowed" => ("Container not allowed for this part", "Behälter für dieses Teil nicht erlaubt"),
        "group" => ("Group split across containers", "Gruppe auf mehrere Behälter verteilt"),
        "duplicate" => ("Placed twice", "Doppelt platziert"),
        "support" => ("Not supported from below", "Von unten nicht gestützt"),
        "load" => ("Load limit exceeded", "Traglast überschritten"),
        "fragile" => ("Load on a fragile part", "Last auf zerbrechlichem Teil"),
        "stackable" => ("Part must not be stacked on", "Teil darf nicht überstapelt werden"),
        "mass" => ("Mass limit exceeded", "Höchstmasse überschritten"),
        "volume" => ("Target volume exceeded", "Zielvolumen überschritten"),
        "balance" => ("Centre of mass out of balance", "Schwerpunkt außerhalb der Toleranz"),
        "unload-order" => ("Against the unloading order", "Gegen die Entladereihenfolge"),
        "interlocked" => ("Parts are interlocked", "Teile sind verhakt"),
        other => return other.to_string(),
    };
    semio_plugin::surface_name(locale, en, de).into()
}

/// 🎯️ The editable token of an objective.
pub fn objective_token(objective: Objective3d) -> &'static str {
    match objective {
        Objective3d::MinimiseExtent => "minimiseExtent",
        Objective3d::MinimiseCount => "minimiseCount",
        Objective3d::MinimiseCost => "minimiseCost",
        Objective3d::MaximiseValue => "maximiseValue",
        Objective3d::SubsetSum => "subsetSum",
    }
}

/// 🧭️ The editable token of an orientation policy: `fixed`, `upright`, `quarter` or `free`; a list has none.
pub fn orientation_token(orientation: &Orientation3d) -> &'static str {
    match orientation {
        Orientation3d::Fixed => "fixed",
        Orientation3d::Upright => "upright",
        Orientation3d::Quarter => "quarter",
        Orientation3d::List { .. } => "list",
        Orientation3d::Free => "free",
    }
}

/// 🧭️ The orientation policy a reader sees.
pub fn orientation(orientation: &Orientation3d, locale: Locale) -> &'static str {
    let (en, de) = match orientation {
        Orientation3d::Fixed => ("fixed", "fest"),
        Orientation3d::Upright => ("upright", "aufrecht"),
        Orientation3d::Quarter => ("quarter turns", "Vierteldrehungen"),
        Orientation3d::List { .. } => ("listed", "Liste"),
        Orientation3d::Free => ("free", "frei"),
    };
    semio_plugin::surface_name(locale, en, de)
}
