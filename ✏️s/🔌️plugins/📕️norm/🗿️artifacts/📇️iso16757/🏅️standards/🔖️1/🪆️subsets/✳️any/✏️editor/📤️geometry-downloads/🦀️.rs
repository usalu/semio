//! 📤️ The IFC and STEP downloads of the shown geometry object: a row that starts the export where the format can carry the detailed body, else the condition it misses.

use crate::handcrafted::projection;
use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult};
use semio_s_artifact_norm_iso16757_model::{part_2::GeometryObject, Iso16757Snapshot};
use semio_s_plugin_norm_app_surface::handcrafted_panels::{action_row, info_row, stack, Panel};
use semio_s_plugin_norm_app_surface::{chrome, fit_surface, ui_value_text};
use semio_ui_locale::Locale;

/// 📄️ One file format: its action, its title and the condition the body has to meet.
struct Format {
    action: &'static str,
    title: (&'static str, &'static str),
    condition: (&'static str, &'static str),
    supports: fn(&GeometryObject) -> bool,
}

const FORMATS: [Format; 2] = [
    Format {
        action: crate::ifc_geometry_route::TOOL_ID,
        title: ("Download IFC geometry", "IFC-Geometrie herunterladen"),
        condition: ("Available for a detailed body that is one box, cylinder or sphere without parameter bindings.", "Verfügbar für einen Detailkörper aus einem Quader, einem Zylinder oder einer Kugel ohne Parameterbindungen."),
        supports: crate::commands::export_ifc_geometry::supports_ifc_geometry,
    },
    Format {
        action: crate::step_work::TOOL_ID,
        title: ("Download STEP geometry", "STEP-Geometrie herunterladen"),
        condition: ("Available for a detailed body that is one box without parameter bindings.", "Verfügbar für einen Detailkörper aus einem Quader ohne Parameterbindungen."),
        supports: supports_step_geometry,
    },
];

fn supports_step_geometry(object: &GeometryObject) -> bool {
    crate::static_box::dimensions(object).is_ok()
}

/// 📤️ Adds the downloads of the geometry object in focus below the geometry window and fits the whole to what is drawn.
pub(crate) fn render(tree: BuiltNode, document: &Iso16757Snapshot, picked: &[String], windows: &TreeWindows<'_>, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let focus = projection::focus_from_picks(document, picked);
    let Some(id) = focus.geometry else { return fit_surface(tree) };
    let Some(object) = document.geometry.objects.get(id.as_str()) else { return fit_surface(tree) };
    let ns = format!("{}.downloads", crate::Surface::Play.body_key(crate::handcrafted::GEOMETRY));
    let rows = FORMATS
        .iter()
        .map(|format| {
            let (key, title) = (format!("{ns}.{}", format.action), chrome(format.title.0, format.title.1, locale));
            if (format.supports)(object) {
                action_row(crate::CONTROLLER_ID, &key, &title, Some(id.clone()), format.action, vec![("geometryId", ui_value_text(&id)?)])
            } else {
                info_row(&key, &title, Some(chrome(format.condition.0, format.condition.1, locale)))
            }
        })
        .collect::<UiAssemblyResult<Vec<_>>>()?;
    let downloads = Panel::new(&ns, windows, crate::CONTROLLER_ID, crate::handcrafted::DOMAIN)?.fixed(&format!("{ns}.formats"), &chrome("Downloads", "Downloads", locale), true, rows)?.build()?;
    stack(vec![tree, downloads]).and_then(fit_surface)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
