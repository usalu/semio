//! 🪟️ Diagrams window body: every diagram of the current focus as a Canvas2d surface, its screen-reader description and its windowed table twin. See [`super`].

use super::*;
use crate::*;
use semio_plugin::scene_surface;

/// 🪟️ Canvas size and theme of one diagrams window, and the controller whose `setFields` the editable marker rows commit through (`None` keeps every marker row read-only).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DiagramsWindowSpec {
    pub width: f64,
    pub height: f64,
    pub dark: bool,
    pub controller_id: Option<&'static str>,
}

impl Default for DiagramsWindowSpec {
    fn default() -> Self {
        Self { width: 560.0, height: 360.0, dark: false, controller_id: None }
    }
}

fn surface_id(body_key: &str, diagram: &Diagram2d) -> String {
    format!("{body_key}.{}", diagram.id.replace(':', "."))
}

fn table_rows(table: &TableTwin) -> Vec<(String, String)> {
    table.rows.iter().enumerate().map(|(index, cells)| (format!("{}", index + 1), cells.join(" · "))).collect()
}

/// 🖊️ The id of the inline editor in the marker row `index` of the table twin of the diagram surface `base`.
pub fn marker_cell_id(base: &str, index: usize) -> String {
    format!("{base}.marker.m{index}.input")
}

/// 🖊️ The arguments the cell of a marker commits with: the marker grip as the handle of an Enter gesture resting at the shown value; the text typed into the cell travels as the `value` of the commit and becomes the typed entry of that gesture, so the row and the drag are one commit path.
fn marker_cell_args(grip: &semio_s_plugin_norm_structural_scene::Handle, rest: f64) -> UiAssemblyResult<UiValue> {
    action_args_map(vec![("handle", ui_value_text(&grip.id)?), ("key", ui_value_text("Enter")?), ("s", UiValue::Number(rest)), ("origin", UiValue::Number(rest))])
}

/// 🖊️ The value of a cell to twelve significant digits without float noise or trailing zeros (`2.5`, `0.000125`); the text re-parses to the same number, so confirming an untouched cell commits nothing.
fn shown_value(value: f64) -> String {
    if value == 0.0 || !value.is_finite() {
        return "0".to_owned();
    }
    let places = (11 - value.abs().log10().floor() as i32).clamp(0, 15) as usize;
    let text = format!("{value:.places$}");
    if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.').to_owned() } else { text }
}

/// 🖊️ One marker row: a read-only tree item, or, for a marker bound to a field, the row with an inline editor cell; the cell shows the bound value in the unit of the field, takes `350 cm` style text (Enter or leaving the cell commits, Escape restores the shown value) and is named by the marker and the unit for a screen reader.
fn marker_item(base: &str, index: usize, diagram: &Diagram2d, marker: &Marker, text: &str, controller_id: Option<&'static str>, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let row_id = format!("{base}.marker.m{index}");
    let editable = controller_id.and_then(|controller| Some((controller, marker_grip(diagram, marker)?, marker_rest(diagram, marker)?)));
    let Some((controller_id, grip, rest)) = editable else { return tree_item_desc(row_id, norm_ui_label(text.to_owned())?, None) };
    let unit = grip.writes.first().map(|write| write.unit.clone()).unwrap_or_default();
    let shown = shown_value(grip.writes.first().map_or(rest, |write| write.value_at(rest)));
    let name = format!("{}, {}", copy_text(&marker.label, locale), chrome("edit value", "Wert bearbeiten", locale));
    let placeholder = if unit.is_empty() { chrome("value", "Wert", locale).to_owned() } else { format!("{} {unit}", chrome("value in", "Wert in", locale)) };
    let input = ui::input(InputKind::Text).value(ui_text(format!("{shown} {unit}").trim())?).placeholder(norm_ui_label(placeholder)?).commit(ui_text("blur")?).try_id(marker_cell_id(base, index)).map_err(|_| ui_error("ui.node.id"))?;
    let bound = bind_on(input, Trigger::Commit, controller_id, "setFields", marker_cell_args(&grip, rest)?)?.try_label(name.as_str()).map_err(|_| ui_error("ui.node.label"))?;
    control_row(&row_id, text, bound.into())
}

fn table_tree(base: &str, diagram: &Diagram2d, table: &TableTwin, windows: Option<&TreeWindows<'_>>, controller_id: Option<&'static str>, locale: Locale, gallery: bool) -> UiAssemblyResult<BuiltNode> {
    let total = diagram.markers.len().min(table.marker_rows.len());
    let row = |index: usize| marker_item(base, index, diagram, &diagram.markers[index], &table.marker_rows[index].join(" · "), controller_id, locale);
    let marker_key = format!("{base}.markers");
    let data_key = format!("{base}.rows");
    let marker_label = Some(norm_ui_label(table.marker_headers.join(" · "))?);
    let data_label = Some(norm_ui_label(table.headers.join(" · "))?);
    let placeholder = norm_ui_label(chrome("No data.", "Keine Daten.", locale))?;
    let tree = PanelTreeBuilder::new(format!("{base}.table").as_str())?;
    let Some(windows) = windows else {
        let rows = if table.rows.is_empty() {
            ui_node_list([tree_item_desc(format!("{data_key}.empty"), placeholder, None)])?
        } else {
            UiFixedList::default()
        };
        return tree.section(&marker_key, marker_label, !gallery, UiFixedList::default())?.section(&data_key, data_label, false, rows)?.build();
    };
    let data = table_rows(table);
    let data_row = |(key, text): &(String, String)| tree_item_desc(format!("{base}.row.{key}"), norm_ui_label(text.clone())?, None);
    let marker_tree = || {
        if gallery || total > semio_ui_contract::UI_FIXED_LIST_ITEMS {
            tree.window_indexed_section(windows, &marker_key, marker_label, !gallery, total, row)
        } else {
            tree.section(&marker_key, marker_label, !gallery, ui_node_list((0..total).map(row))?)
        }
    };
    let tree = if gallery && windows.is_open(&data_key, false) {
        if let Some(first) = data.first() {
            let probe = data_row(first)?;
            let tree = windows.with_sibling_row_reserve(&probe, marker_tree);
            semio_plugin::retire_unplaced(probe);
            tree?
        } else {
            marker_tree()?
        }
    } else {
        marker_tree()?
    };
    tree.window_section_or_placeholder(windows, &data_key, data_label, false, &data, data_row, placeholder)?.build()
}

/// 🏷️ Text owned by one diagram, with the same identity for short and chunked content.
fn diagram_text(base: &str, role: &str, text: &str) -> UiAssemblyResult<BuiltNode> {
    let mut node = render_text_chunks(text)?;
    node.key = ui_text(format!("{base}.{role}"))?;
    Ok(node)
}

fn diagram_nodes(body_key: &str, diagram: &Diagram2d, spec: &DiagramsWindowSpec, locale: Locale, show_heading: bool) -> UiAssemblyResult<Vec<BuiltNode>> {
    let base = surface_id(body_key, diagram);
    let (canvas, _) = diagram_scene(diagram, &LoweringOptions { width: spec.width, height: spec.height, locale, dark: spec.dark, selected: None, hovered: None, min_target_px: crate::device_profiles::touch_hit_px() });
    let mut children = Vec::with_capacity(5);
    if show_heading {
        children.push(diagram_text(&base, "title", &copy_text(&diagram.title, locale))?);
        if let Some(basis) = diagram.basis() {
            children.push(diagram_text(&base, "basis", &copy_text(basis, locale))?);
        }
    }
    let summary = semio_ui_contract::UiText::clipped(&surface_description(diagram, locale));
    children.push(scene_surface(&base, semio_ui_contract::SurfaceKind::Canvas2d, &canvas, copy_text(&diagram.title, locale), Some(summary.as_str()))?);
    children.push(diagram_text(&base, "description", &clipped_text(&accessible_description(diagram, locale), Some(("the table below holds every marker", "die Tabelle unten enthält alle Markierungen")), locale))?);
    Ok(children)
}

/// ✂️ The bytes of one text a window shows before it is shortened; a text of this length still leaves room for the rows around it.
pub const TEXT_BYTES_MAX: usize = 2_048;

/// ✂️ `text`, or its first clauses with how much of it they are and the `place` that holds the rest, so that a text naming every entry of a long list cannot use up the window.
pub fn clipped_text(text: &str, place: Option<(&str, &str)>, locale: Locale) -> String {
    if text.len() <= TEXT_BYTES_MAX {
        return text.to_owned();
    }
    let mut end = TEXT_BYTES_MAX;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    let end = text[..end].rfind([';', '.', ',']).map_or(end, |at| at + 1);
    let (shown, total) = (text[..end].chars().count(), text.chars().count());
    let (rest_en, rest_de) = place.map_or_else(Default::default, |(en, de)| (format!(", {en}"), format!(", {de}")));
    format!("{} {}", &text[..end], chrome(&format!("[Text shortened: {shown} of {total} characters{rest_en}.]"), &format!("[Text gekürzt: {shown} von {total} Zeichen{rest_de}.]"), locale))
}

/// ♻️ Refuses a built node: it is retired before the error leaves, so no arena value is dropped unretired.
fn refuse(node: BuiltNode, error: PluginAssemblyError) -> UiAssemblyResult<BuiltNode> {
    semio_plugin::retire_unplaced(node);
    Err(error)
}

/// ♻️ Appends a built node; its error retires the nodes built before it.
fn push_or_retire(children: &mut Vec<BuiltNode>, node: UiAssemblyResult<BuiltNode>) -> UiAssemblyResult<()> {
    match node {
        Ok(node) => children.push(node),
        Err(error) => {
            children.drain(..).for_each(semio_plugin::retire_unplaced);
            return Err(error);
        }
    }
    Ok(())
}

/// 💳️ The retained nodes the drawings of one window may hold. The reconciler refuses a window above 8 MiB and each node costs it up to about 100 KiB, so this is below 5 MiB; the table rows and the other rows of the window need the rest.
pub const DRAWINGS_NODES_MAX: usize = 48;

/// 💳️ [`DRAWINGS_NODES_MAX`] of a window that also holds other rows.
pub const CARDS_NODES_MAX: usize = 32;

/// 🧮️ The nodes of a card beside its drawing: its row, its column and its table with two closed sections.
const CARD_FRAME_NODES: usize = 5;

fn node_count(node: &BuiltNode) -> usize {
    1 + node.children.iter().map(node_count).sum::<usize>()
}

/// 🧮️ The nodes the card of `diagram` holds while its table is closed.
pub fn card_nodes(body_key: &str, diagram: &Diagram2d, spec: &DiagramsWindowSpec, locale: Locale) -> UiAssemblyResult<usize> {
    let nodes = diagram_nodes(body_key, diagram, spec, locale, false)?;
    let count = CARD_FRAME_NODES + nodes.iter().map(node_count).sum::<usize>();
    nodes.into_iter().for_each(semio_plugin::retire_unplaced);
    Ok(count)
}

/// 🧮️ What the only drawing of a window costs while its data rows are closed: all its nodes, and how many of them its own windows charge to the ledger.
pub fn drawing_nodes(body_key: &str, diagram: &Diagram2d, spec: &DiagramsWindowSpec, locale: Locale) -> UiAssemblyResult<(usize, usize)> {
    let windows = TreeWindows::unhosted();
    let before = windows.nodes_remaining();
    let nodes = single_drawing(body_key, diagram, spec, &windows, locale)?;
    let count = 1 + nodes.iter().map(node_count).sum::<usize>();
    nodes.into_iter().for_each(semio_plugin::retire_unplaced);
    Ok((count, before - windows.nodes_remaining()))
}

/// 📈️ The parts of the only drawing of a window: its texts, its canvas and its table twin.
fn single_drawing(body_key: &str, diagram: &Diagram2d, spec: &DiagramsWindowSpec, windows: &TreeWindows<'_>, locale: Locale) -> UiAssemblyResult<Vec<BuiltNode>> {
    let mut children = diagram_nodes(body_key, diagram, spec, locale, true)?;
    push_or_retire(&mut children, table_tree(&surface_id(body_key, diagram), diagram, &table_twin(diagram, locale), Some(windows), spec.controller_id, locale, false))?;
    Ok(children)
}

/// 🎟️ Which diagrams of a window are drawn, as the nodes each then holds: failing ones first, then in order, while `nodes_max` lasts; the first of them always.
pub fn drawn_diagrams(body_key: &str, diagrams: &[Diagram2d], spec: &DiagramsWindowSpec, locale: Locale, nodes_max: usize) -> UiAssemblyResult<Vec<Option<usize>>> {
    let mut order: Vec<usize> = (0..diagrams.len()).collect();
    order.sort_by_key(|&index| !diagrams[index].markers.iter().any(|marker| marker.utilisation.is_some_and(|utilisation| utilisation > 1.0)));
    let (mut drawn, mut used) = (vec![None; diagrams.len()], 0);
    for index in order {
        if used >= nodes_max {
            break;
        }
        let nodes = card_nodes(body_key, &diagrams[index], spec, locale)?;
        if used == 0 || used + nodes <= nodes_max {
            (drawn[index], used) = (Some(nodes), used + nodes);
        }
    }
    Ok(drawn)
}

/// 🖼️ The card of a diagram as `drawn` decides: its drawing, whose nodes are charged to the ledger twice over so that opened table rows stay within the window, or the row that says how to see it.
fn budgeted_card(body_key: &str, diagram: &Diagram2d, drawn: Option<usize>, spec: &DiagramsWindowSpec, windows: &TreeWindows<'_>, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let Some(nodes) = drawn else { return undrawn_card(body_key, diagram, locale) };
    let _ = windows.try_debit_unreserved(2 * nodes);
    gallery_card(body_key, diagram, spec, windows, locale)
}

/// 📕️ The row of a diagram that is not drawn: its title and how to see it.
fn undrawn_card(body_key: &str, diagram: &Diagram2d, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let note = chrome("not drawn: select the part to see it", "nicht gezeichnet: Bauteil auswählen, um es zu sehen", locale);
    tree_item_desc(format!("{}.item", surface_id(body_key, diagram)), norm_ui_label(copy_text(&diagram.title, locale).to_owned())?, Some(note.to_owned()))
}

/// 🔑️ The key of the scrolling list of cards of the body `body_key`.
pub fn cards_key(body_key: &str) -> String {
    format!("{body_key}.cards")
}

fn gallery_card(body_key: &str, diagram: &Diagram2d, spec: &DiagramsWindowSpec, windows: &TreeWindows<'_>, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let base = surface_id(body_key, diagram);
    let table = table_twin(diagram, locale);
    let mut children = diagram_nodes(body_key, diagram, spec, locale, false)?;
    push_or_retire(&mut children, table_tree(&base, diagram, &table, None, spec.controller_id, locale, true))?;
    let card = ui::column()
        .try_id(format!("{base}.card")).map_err(|_| ui_error("ui.node.id"))?
        .try_children(children).map_err(|_| ui_error("ui.node.children"))?
        .try_build().map_err(|_| ui_error("ui.node.build"))?;
    let mut row = ui::tree_item(norm_ui_label(copy_text(&diagram.title, locale))?)
        .try_id(format!("{base}.item")).map_err(|_| ui_error("ui.node.id"))?
        .try_child(card).map_err(|_| ui_error("ui.node.child"))?
        .try_build().map_err(|_| ui_error("ui.node.build"))?;
    let table = match windows.with_row_chrome(&row, || table_tree(&base, diagram, &table, Some(windows), spec.controller_id, locale, true)) {
        Ok(table) => table,
        Err(error) => return refuse(row, error),
    };
    let Some(slot) = row.children.get_mut(0).and_then(|card| card.children.iter_mut().next_back()) else {
        semio_plugin::retire_unplaced(table);
        return refuse(row, ui_error("ui.node.child"));
    };
    semio_plugin::retire_unplaced(std::mem::replace(slot, table));
    Ok(row)
}

/// 📈️ The drawings of a window that also holds other rows: a scrolling list of cards on the ledger those rows are charged to, where a card larger than what is left is a title row, unlike [`render_diagrams`], whose gallery owns the whole body.
pub fn render_diagram_cards(body_key: &str, diagrams: &[Diagram2d], spec: &DiagramsWindowSpec, windows: &TreeWindows<'_>, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let nodes = crate::accessibility::published_nodes::diagram_window_nodes(diagrams, crate::viewport3d::config::Lang::of(locale));
    crate::accessibility::published_nodes::publish("diagrams", &crate::accessibility::published_nodes::domain_of_body(body_key), nodes);
    let room = windows.nodes_remaining().saturating_sub(1);
    let drawn: Vec<Option<usize>> = drawn_diagrams(body_key, diagrams, spec, locale, CARDS_NODES_MAX)?.into_iter().map(|nodes| nodes.filter(|nodes| *nodes <= room)).collect();
    PanelTreeBuilder::new(format!("{body_key}.gallery").as_str())?
        .window_indexed_section(windows, &cards_key(body_key), Some(norm_ui_label(chrome("Diagrams", "Diagramme", locale))?), true, diagrams.len(), |index| budgeted_card(body_key, &diagrams[index], drawn[index], spec, windows, locale))?
        .build()
}

/// 📕️ The drawings of a window that has no room for any of them: a scrolling list of their titles, each saying how to see it.
pub fn render_undrawn_diagrams(body_key: &str, diagrams: &[Diagram2d], windows: &TreeWindows<'_>, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let nodes = crate::accessibility::published_nodes::diagram_window_nodes(diagrams, crate::viewport3d::config::Lang::of(locale));
    crate::accessibility::published_nodes::publish("diagrams", &crate::accessibility::published_nodes::domain_of_body(body_key), nodes);
    PanelTreeBuilder::new(format!("{body_key}.gallery").as_str())?
        .window_indexed_section(windows, &cards_key(body_key), Some(norm_ui_label(chrome("Diagrams", "Diagramme", locale))?), true, diagrams.len(), |index| undrawn_card(body_key, &diagrams[index], locale))?
        .build()
}

/// 📈️ The diagrams window body for `body_key`; an empty set shows a hint instead of an empty canvas. The ledger of `windows` alone prices the cards: it may build a card several times with fewer nested rows, so a count kept here would charge every attempt. Every diagram is published for the screen reader as an image node described by the table node of its twin.
pub fn render_diagrams(body_key: &str, diagrams: &[Diagram2d], spec: &DiagramsWindowSpec, windows: &TreeWindows<'_>, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let lang = crate::viewport3d::config::Lang::of(locale);
    crate::accessibility::published_nodes::publish("diagrams", &crate::accessibility::published_nodes::domain_of_body(body_key), crate::accessibility::published_nodes::diagram_window_nodes(diagrams, lang));
    if diagrams.is_empty() {
        return render_text(chrome("Select a member, joint or check to see its diagrams.", "Bauteil, Anschluss oder Nachweis wählen, um dessen Diagramme zu sehen.", locale));
    }
    if diagrams.len() > 1 {
        let drawn = drawn_diagrams(body_key, diagrams, spec, locale, DRAWINGS_NODES_MAX)?;
        return PanelTreeBuilder::indexed_body(&format!("{body_key}.gallery"), windows, &cards_key(body_key), norm_ui_label(chrome("Diagrams", "Diagramme", locale))?, diagrams.len(), |index| budgeted_card(body_key, &diagrams[index], drawn[index], spec, windows, locale));
    }
    ui::column().try_children(single_drawing(body_key, &diagrams[0], spec, windows, locale)?).map_err(|_| ui_error("ui.node.children"))?.try_build().map_err(|_| ui_error("ui.node.build"))
}
