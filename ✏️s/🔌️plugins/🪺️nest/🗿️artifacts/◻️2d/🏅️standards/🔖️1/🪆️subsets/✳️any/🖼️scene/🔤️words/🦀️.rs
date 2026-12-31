//! 🔤️ The English and German words of orientations and broken rules.

use semio_s_artifact_nest_2d_schema::standards::v1::subsets::any::schema::snapshot::Nest2dOrientation;
use semio_s_plugin_nest_engine::planar::ViolationKind;
use semio_ui_locale::Locale;

fn degrees(values: &[f64]) -> String {
    values.iter().map(ToString::to_string).collect::<Vec<_>>().join(",")
}

/// 🔤️ The editable token: `fixed`, `free`, `step:90` or `list:0,180`.
pub fn orientation_token(orientation: &Nest2dOrientation) -> String {
    match orientation {
        Nest2dOrientation::Fixed => "fixed".into(),
        Nest2dOrientation::Step(step) => format!("step:{}", step.degrees),
        Nest2dOrientation::List(list) => format!("list:{}", degrees(&list.degrees)),
        Nest2dOrientation::Free => "free".into(),
    }
}

/// 🔤️ The orientation a reader sees.
pub fn orientation(orientation: &Nest2dOrientation, locale: Locale) -> String {
    let say = |en: &'static str, de: &'static str| semio_plugin::surface_name(locale, en, de);
    match orientation {
        Nest2dOrientation::Fixed => say("fixed", "fest").into(),
        Nest2dOrientation::Step(step) => format!("{} {}°", say("every", "alle"), step.degrees),
        Nest2dOrientation::List(list) => format!("{}°", degrees(&list.degrees)),
        Nest2dOrientation::Free => say("free", "frei").into(),
    }
}

/// 🚨️ One broken rule in words.
pub fn violation(kind: ViolationKind, locale: Locale) -> &'static str {
    let (en, de) = match kind {
        ViolationKind::Overlap => ("Parts overlap", "Teile überlappen"),
        ViolationKind::Spacing => ("Parts are too close", "Teile liegen zu dicht"),
        ViolationKind::OutsideStock => ("Outside the stock", "Außerhalb des Materials"),
        ViolationKind::Defect => ("On a defect", "Auf einer Fehlstelle"),
        ViolationKind::QualityZone => ("Quality grade too low", "Güteklasse zu niedrig"),
        ViolationKind::Rotation => ("Rotation not allowed", "Drehung nicht erlaubt"),
        ViolationKind::Mirroring => ("Mirroring not allowed", "Spiegeln nicht erlaubt"),
        ViolationKind::Grain => ("Against the grain", "Gegen die Faserrichtung"),
        ViolationKind::Material => ("Wrong material or thickness", "Falscher Werkstoff oder falsche Dicke"),
        ViolationKind::StockNotAllowed => ("Stock not allowed for this part", "Material für dieses Teil nicht erlaubt"),
        ViolationKind::Group => ("Group split across sheets", "Gruppe auf mehrere Tafeln verteilt"),
        ViolationKind::Guillotine => ("Not guillotine-cuttable", "Nicht mit Guillotineschnitten trennbar"),
        ViolationKind::Duplicate => ("Placed twice", "Doppelt platziert"),
        ViolationKind::UnknownInstance => ("Unknown copy", "Unbekanntes Stück"),
        ViolationKind::UnknownStock => ("Unknown stock", "Unbekanntes Material"),
        ViolationKind::Support => ("Not supported from below", "Von unten nicht gestützt"),
        ViolationKind::Load => ("Load limit exceeded", "Traglast überschritten"),
        ViolationKind::Fragile => ("Load on a fragile item", "Last auf zerbrechlichem Teil"),
        ViolationKind::Stackable => ("Item must not be stacked on", "Teil darf nicht überstapelt werden"),
        ViolationKind::Mass => ("Mass limit exceeded", "Höchstmasse überschritten"),
        ViolationKind::Volume => ("Target volume exceeded", "Zielvolumen überschritten"),
        ViolationKind::Balance => ("Centre of mass out of balance", "Schwerpunkt außerhalb der Toleranz"),
        ViolationKind::UnloadOrder => ("Against the unloading order", "Gegen die Entladereihenfolge"),
        ViolationKind::Interlocked => ("Parts are interlocked", "Teile sind verhakt"),
    };
    semio_plugin::surface_name(locale, en, de)
}
