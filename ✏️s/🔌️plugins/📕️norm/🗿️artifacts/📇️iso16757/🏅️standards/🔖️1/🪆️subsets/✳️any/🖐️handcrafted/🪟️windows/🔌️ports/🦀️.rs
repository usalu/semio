//! 🔌️ ISO 16757 connection ports: the ports of the geometry object of the selected product with medium, type, position and facing direction (ISO 16757-2); the editor updates a port by its position and direction components, every port has a table twin and a sentence for the screen reader.

use super::super::projection::{self, PortRow};
use super::super::{elided, info_row, Context, DOMAIN, PORTS};
use semio_plugin::{tree_group, ui_node_list, BuiltNode, UiAssemblyResult};
use semio_s_plugin_norm_app_surface::handcrafted_panels::{number_input_row, number_text, Panel};
use semio_s_plugin_norm_app_surface::chrome;
use semio_ui_locale::Locale;

fn point(values: [f64; 3], locale: Locale) -> String {
    format!("({})", values.iter().map(|value| number_text(*value, locale)).collect::<Vec<_>>().join("; "))
}

fn sentence(object: &str, rows: &[PortRow], locale: Locale) -> String {
    if rows.is_empty() {
        return format!("{object}: {}", chrome("no connection ports.", "keine Anschlüsse.", locale));
    }
    let list = rows.iter().map(|port| format!("{} ({}, {}) {} {} m, {} {}", port.id, projection::medium_word(&port.medium, locale), projection::port_type_word(&port.port_type, locale), chrome("at", "bei", locale), point(port.position, locale), chrome("facing", "gerichtet", locale), projection::facing(port.direction))).collect::<Vec<_>>().join("; ");
    let counted = format!("{object}: {}.", projection::counted(rows.len(), ("connection port", "Anschluss"), ("connection ports", "Anschlüsse"), locale));
    let whole = format!("{counted} {list}.");
    if elided(&whole) == whole { whole } else { format!("{counted} {}", chrome("The table below lists every port.", "Die Tabelle unten nennt jeden Anschluss.", locale)) }
}

fn direction_path(object: &str, port: &str, index: usize) -> String {
    format!("geometry.objects.{object}.ports[id={port}].direction[{index}]")
}

fn port_group(port: &PortRow, context: &Context<'_, '_>, ns: &str) -> UiAssemblyResult<BuiltNode> {
    let locale = context.locale;
    let id = format!("{ns}.port.{}", port.id);
    let label = format!("{} — {} ({})", port.id, projection::medium_word(&port.medium, locale), projection::port_type_word(&port.port_type, locale));
    let mut children = vec![info_row(&format!("{id}.facing"), &format!("{}: {}", chrome("Direction", "Richtung", locale), projection::facing(port.direction)), Some(point(port.direction, locale)))?];
    if context.surface.editable() && projection::selector_safe(&port.id) && projection::selector_safe(&port.object) {
        for (index, axis) in ["x", "y", "z"].into_iter().enumerate() {
            children.push(number_input_row(context.surface.controller(), &format!("{id}.{axis}"), &format!("{} {axis} [m]", chrome("Position", "Position", locale)), port.position[index], &format!("geometry.objects.{}.ports[id={}].position[{index}]", port.object, port.id))?);
            children.push(number_input_row(context.surface.controller(), &format!("{id}.direction.{axis}"), &format!("{} {axis}", chrome("Direction", "Richtung", locale)), port.direction[index], &direction_path(&port.object, &port.id, index))?);
        }
    } else {
        children.push(info_row(&format!("{id}.position"), &format!("{} [m]", chrome("Position", "Position", locale)), Some(point(port.position, locale)))?);
    }
    tree_group(id, elided(&label).as_str(), false, ui_node_list(children.into_iter().map(Ok))?)
}

/// 🔌️ The body of the connection ports window.
pub fn render(context: &Context<'_, '_>) -> UiAssemblyResult<BuiltNode> {
    let ns = context.surface.body_key(PORTS);
    let locale = context.locale;
    let focus = projection::focus_from_picks(context.document, context.picked);
    let geometry = focus.geometry.unwrap_or_default();
    let rows = projection::port_rows(context.document, &geometry);
    let text = if geometry.is_empty() { chrome("The selected product has no geometry object.", "Das gewählte Produkt hat kein Geometrieobjekt.", locale) } else { sentence(&geometry, &rows, locale) };
    Panel::new(&ns, context.windows, context.surface.controller(), DOMAIN)?
        .fixed(&format!("{ns}.text"), &chrome("Text alternative", "Textalternative", locale), true, vec![info_row(&format!("{ns}.text.summary"), &text, None)?])?
        .windowed(&format!("{ns}.ports"), &chrome("Connection ports", "Anschlüsse", locale), true, &rows, &chrome("This geometry object has no ports.", "Dieses Geometrieobjekt hat keine Anschlüsse.", locale), |port| port_group(port, context, &ns))?
        .windowed(&format!("{ns}.table"), &chrome("Table of the ports", "Tabelle der Anschlüsse", locale), false, &rows, &chrome("No rows.", "Keine Zeilen.", locale), |port| info_row(&format!("{ns}.table.{}", port.id), &format!("{} · {} · {}", port.id, projection::medium_word(&port.medium, locale), projection::port_type_word(&port.port_type, locale)), Some(format!("{} · {}", point(port.position, locale), projection::facing(port.direction)))))?
        .build()
}
