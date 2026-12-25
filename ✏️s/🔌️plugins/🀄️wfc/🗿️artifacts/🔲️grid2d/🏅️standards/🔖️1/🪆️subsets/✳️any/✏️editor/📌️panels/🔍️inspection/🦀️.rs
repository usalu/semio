//! 🔍️ The grid inspector on the framework's Details tab: what the `cell` selection holds — one cell, several cells, a tile or a rule — and, with nothing selected, the problem and its last solve. Every state is written out in words.

use super::artifact::{action_item, action_text, capacity, direction_name, text, tile_label, ui_label, ui_text, WFC_GRID2D_CONTROLLER_ID};
use crate::editor::grid2d::cells::{self, CellDomain, Consistent, Hand};
use crate::editor::grid2d::modes::edit::tools::fill::{Grid2dFillPayload, Grid2dSearchCell, MAXIMUM_UNDONE, MAXIMUM_WAVE};
use crate::schema::inferences::Grid2dInferenceCommit;
use crate::schema::snapshot::{WfcAdjacencyRule2d, WfcDirection2d, WfcTile2d, WfcTileMedia2d};
use crate::Grid2dSnapshot;
use semio_plugin::{Buildable, BuiltNode, HasBase, HasChildren, PanelGroup, PanelTabDefinition, PanelTabKind, PanelTreeBuilder, TreeWindows, UiAssemblyResult, UiText, UiValue, ViewModel, FRAMEWORK_PANEL_TAB_INSPECTION_ID, FRAMEWORK_PANEL_TAB_INSPECTION_LABEL};
use semio_ui_locale::{Locale, LocalizedLabel};

pub const BODY_KEY: &str = "wfc.grid2d.inspection";
const ROOT: &str = "wfc-grid2d-inspector";
/// 🪞️ The symmetry classes in the order the inspector steps through them.
const SYMMETRIES: [&str; 7] = ["none", "x", "i", "diagonal", "t", "l", "f"];
/// ✂️ The most tile names one row lists before it counts the rest.
const LISTED_NAMES: usize = 8;

pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_INSPECTION_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_INSPECTION_LABEL, "Inspektion"),
        group: PanelGroup::Details,
        body_key: Some(BODY_KEY.into()),
        children: Vec::new(),
    }
}

/// 📇️ One inspector row before it becomes a tree item.
#[derive(Default)]
struct Row {
    key: String,
    label: String,
    value: String,
    granularity: Option<&'static str>,
    actions: Vec<(&'static str, String, &'static str, Vec<(&'static str, String)>)>,
}

impl Row {
    fn new(key: impl AsRef<str>, label: impl Into<String>, value: impl Into<String>) -> Self {
        Self { key: format!("{ROOT}.{}", key.as_ref()), label: label.into(), value: value.into(), ..Self::default() }
    }

    fn pick(mut self, id: String, granularity: &'static str) -> Self {
        self.key = id;
        self.granularity = Some(granularity);
        self
    }

    fn action(mut self, slug: &'static str, label: &str, command: &'static str, values: Vec<(&'static str, String)>) -> Self {
        self.actions.push((slug, label.to_string(), command, values));
        self
    }

    fn build(&self) -> UiAssemblyResult<BuiltNode> {
        let mut actions = Vec::with_capacity(self.actions.len());
        for (slug, label, command, values) in &self.actions {
            let mut admitted: Vec<(&'static str, UiValue)> = Vec::with_capacity(values.len());
            for (name, value) in values {
                admitted.push((*name, action_text(value)?));
            }
            actions.push(action_item(format!("{}.{slug}", self.key), UiText::clipped(label).as_str(), command, admitted)?);
        }
        let mut builder = semio_ui_contract::tree_item(ui_label(UiText::clipped(&self.label).as_str())?).try_id(self.key.clone()).map_err(|_| capacity())?;
        if !self.value.is_empty() {
            builder = builder.description(UiText::clipped(&self.value));
        }
        for action in actions {
            builder = builder.try_child(action).map_err(|_| capacity())?;
        }
        let mut node = builder.try_build().map_err(|_| capacity())?;
        if let (Some(granularity), semio_plugin::Component::TreeItem(props)) = (self.granularity, &mut node.component) {
            props.granularity = Some(ui_text(granularity)?);
        }
        Ok(node)
    }
}

/// 🗂️ One inspector section: a stable slug, its heading and its rows.
type Section = (&'static str, String, Vec<Row>);

fn tile_name(tile: &WfcTile2d) -> String {
    tile.label.clone().unwrap_or_else(|| tile.id.clone())
}

fn names(document: &Grid2dSnapshot, tiles: &[u32], locale: Locale) -> String {
    let listed: Vec<String> = tiles.iter().take(LISTED_NAMES).filter_map(|tile| document.tiles.get(*tile as usize)).map(tile_name).collect();
    match tiles.len().saturating_sub(LISTED_NAMES) {
        0 if listed.is_empty() => text(locale, "none", "keine").to_string(),
        0 => listed.join(", "),
        rest => format!("{}, +{rest}", listed.join(", ")),
    }
}

fn media_name(media: &WfcTileMedia2d, locale: Locale) -> String {
    match media {
        WfcTileMedia2d::Vector { paths } => format!("{} ({})", text(locale, "Vector", "Vektor"), paths.len()),
        WfcTileMedia2d::Bitmap { width, height, .. } => format!("Bitmap {width}×{height}"),
        WfcTileMedia2d::Image { child } => format!("{} {}", text(locale, "Image", "Bild"), child.child_id),
    }
}

fn state_name(hand: &Hand<'_>, domain: Option<&CellDomain>, solved: bool, cell: (u32, u32), locale: Locale) -> &'static str {
    if hand.masked.contains(&cell) {
        text(locale, "Masked", "Ausgeblendet")
    } else if domain.is_some_and(|domain| domain.count == 0) {
        text(locale, "Contradiction, no tile fits", "Widerspruch, keine Kachel passt")
    } else if hand.pinned.contains_key(&cell) {
        text(locale, "Pinned", "Angeheftet")
    } else if hand.restricted.contains_key(&cell) {
        text(locale, "Restricted", "Eingeschränkt")
    } else if solved {
        text(locale, "Collapsed", "Kollabiert")
    } else if domain.is_some_and(|domain| domain.count == 1) {
        text(locale, "Decided by the rules", "Durch die Regeln festgelegt")
    } else {
        text(locale, "Open", "Offen")
    }
}

/// 🧰️ What can be done with the selected cells; keeping is offered only where a solve shows a tile to keep.
fn selection_actions(locale: Locale, keepable: bool) -> Vec<Row> {
    let mut rows = vec![
        Row::new("release", text(locale, "Release pins and restrictions", "Anheftungen und Einschränkungen lösen"), "Shift+U / Delete").action("run", text(locale, "Release", "Lösen"), "release-cells", Vec::new()),
        Row::new("collapse", text(locale, "Collapse selected cells", "Ausgewählte Zellen kollabieren"), "Shift+Enter").action("run", text(locale, "Collapse", "Kollabieren"), "collapse-selected", Vec::new()),
        Row::new("keep", text(locale, "Keep the shown tiles as pins", "Gezeigte Kacheln als Anheftungen behalten"), "Shift+K").action("run", text(locale, "Keep", "Behalten"), "keep-preview", Vec::new()),
        Row::new("mask", text(locale, "Mask or unmask", "Ausblenden oder einblenden"), "Shift+M").action("run", text(locale, "Toggle", "Umschalten"), "toggle-mask-cells", Vec::new()),
    ];
    rows.retain(|row| keepable || !row.key.ends_with(".keep"));
    rows
}

/// 🩺️ Why no tile fits a cell, and what a person can do about it.
fn cause(hand: &Hand<'_>, cell: (u32, u32), locale: Locale) -> &'static str {
    if hand.pinned.contains_key(&cell) {
        text(locale, "Its pin does not fit the neighbours: release it", "Ihre Anheftung passt nicht zu den Nachbarn: lösen")
    } else if hand.restricted.contains_key(&cell) {
        text(locale, "Its restriction leaves no tile: release it", "Ihre Einschränkung lässt keine Kachel: lösen")
    } else {
        text(locale, "Pins or restrictions around it: release one", "Anheftungen oder Einschränkungen ringsum: eine lösen")
    }
}

/// ☑️ Every tile as a candidate of the selected cells, saying whether all of them still allow it.
fn candidate_rows(document: &Grid2dSnapshot, consistent: &Consistent, selected: &[(u32, u32)], locale: Locale) -> Vec<Row> {
    let hand = Hand::of(document);
    let open: Vec<(u32, u32)> = selected.iter().copied().filter(|cell| !hand.masked.contains(cell)).collect();
    document
        .tiles
        .iter()
        .enumerate()
        .map(|(index, tile)| {
            let allowed = open
                .iter()
                .filter(|cell| match (hand.pinned.get(cell), hand.restricted.get(cell)) {
                    (Some(pinned), _) => *pinned == tile.id,
                    (None, Some(allowed)) => allowed.contains(&tile.id),
                    (None, None) => true,
                })
                .count();
            let possible = open.iter().filter(|(x, y)| consistent.domains.get((y * document.width + x) as usize).is_some_and(|domain| domain.tiles.contains(&(index as u32)))).count();
            let excluded = open.iter().filter(|cell| hand.restricted.get(cell).is_some_and(|allowed| !allowed.contains(&tile.id))).count();
            let state = if excluded > 0 {
                format!("{} {excluded}/{}", text(locale, "Unavailable, excluded by restriction in", "Nicht verfügbar, durch Einschränkung ausgeschlossen in"), open.len())
            } else if allowed == 0 {
                text(locale, "Excluded by hand", "Von Hand ausgeschlossen").to_string()
            } else if possible == 0 {
                text(locale, "Excluded by the rules", "Durch die Regeln ausgeschlossen").to_string()
            } else if open.len() == 1 {
                text(locale, "Candidate", "Kandidat").to_string()
            } else {
                format!("{} {possible}/{}", text(locale, "Candidate in", "Kandidat in"), open.len())
            };
            let value = format!("{state} · {} {} · {} {} · {}", text(locale, "weight", "Gewicht"), tile.weight, text(locale, "symmetry", "Symmetrie"), tile.symmetry.label(), media_name(&tile.media, locale));
            let tile_id = vec![("tileId", tile.id.clone())];
            let row = Row::new(format!("candidate.{}", tile.id), tile_name(tile), value);
            let row = if excluded > 0 { row } else { row.action("pin", text(locale, "Pin", "Anheften"), "pin-cells", tile_id.clone()) };
            row.action("toggle", text(locale, "Toggle candidate", "Kandidat umschalten"), "restrict-cells", tile_id)
        })
        .collect()
}

/// 🧾️ What the candidate list computes: the rules propagated from pins and restrictions, whatever a solve shows; a contradiction stops that propagation.
fn candidates_heading(consistent: &Consistent, locale: Locale) -> &'static str {
    if consistent.contradiction.is_some() || consistent.unsatisfiable {
        text(locale, "Candidates, rules contradict", "Kandidaten, Regelwiderspruch")
    } else {
        text(locale, "Candidates by the rules", "Kandidaten nach Regeln")
    }
}

fn neighbour_rows(document: &Grid2dSnapshot, consistent: &Consistent, cell: (u32, u32), locale: Locale) -> Vec<Row> {
    let hand = Hand::of(document);
    let mut listed = vec![cell];
    WfcDirection2d::ALL
        .into_iter()
        .map(|direction| {
            let key = format!("neighbour.{}", crate::standards::v1::subsets::any::io::text::snapshot::direction_token(direction));
            let label = direction_name(direction, locale);
            let Some(next) = cells::neighbour(document, cell.0, cell.1, direction) else {
                return Row::new(key, label, text(locale, "Grid edge", "Rasterrand"));
            };
            let domain = consistent.domains.get((next.1 * document.width + next.0) as usize);
            let wrapped = next.0.abs_diff(cell.0) > 1 || next.1.abs_diff(cell.1) > 1;
            let value = format!(
                "({}, {}){} · {} · {}",
                next.0,
                next.1,
                if wrapped { text(locale, " wrapped", " umlaufend") } else { "" },
                state_name(&hand, domain, false, next, locale),
                names(document, domain.map_or(&[][..], |domain| domain.tiles.as_slice()), locale)
            );
            let row = Row::new(key, label, value);
            if listed.contains(&next) {
                return row;
            }
            listed.push(next);
            row.pick(cells::cell_id(next.0, next.1), cells::GRANULARITY_CELL)
        })
        .collect()
}

/// 🌊️ What the last search step did to one cell, in the words of the board's marks: crossed when no tile fits, taken back when the search has already rewound a contradiction.
fn last_step(cell: &Grid2dSearchCell, locale: Locale) -> String {
    let contradiction = if cell.domain.count == 0 {
        Some(text(locale, "⚠ no tile fits", "⚠ keine Kachel passt").to_string())
    } else {
        cell.contradicted.then(|| format!("{} · {} {}", text(locale, "⚠ contradicted, taken back", "⚠ Widerspruch, zurückgenommen"), cell.domain.count, text(locale, "possible again", "wieder möglich")))
    };
    let others = [
        (cell.active, text(locale, "▶ being decided", "▶ wird entschieden")),
        (cell.narrowed, text(locale, "≈ narrowed just now", "≈ gerade eingegrenzt")),
        (cell.taken_back && !cell.contradicted, text(locale, "↶ taken back", "↶ zurückgenommen")),
    ];
    contradiction.into_iter().chain(others.into_iter().filter(|(holds, _)| *holds).map(|(_, words)| words.to_string())).collect::<Vec<_>>().join(" · ")
}

/// 🔭️ The solve of the selected cells as of its last tick: one cell in full, several as counts.
fn search_rows(document: &Grid2dSnapshot, live: &Grid2dFillPayload, selected: &[(u32, u32)], locale: Locale) -> Vec<Row> {
    let hand = Hand::of(document);
    let indices: Vec<u32> = selected.iter().filter(|cell| !hand.masked.contains(cell)).map(|(x, y)| y * document.width + x).collect();
    let searched = live.search_cells(&indices);
    let state = |cell: &Grid2dSearchCell| match cell.domain.count {
        0 => text(locale, "Contradicted", "Widersprüchlich"),
        1 => text(locale, "Decided by the search", "In der Suche entschieden"),
        _ => text(locale, "Open", "Offen"),
    };
    let mut rows = Vec::new();
    match searched.as_slice() {
        [] => {}
        [cell] => {
            rows.push(Row::new("search.state", text(locale, "State", "Zustand"), state(cell)));
            if let Some(tile) = cell.domain.decided().and_then(|tile| document.tiles.get(tile as usize)) {
                rows.push(Row::new("search.tile", text(locale, "Tile", "Kachel"), tile_name(tile)));
            }
            let left = if cell.domain.tiles.is_empty() { cell.domain.count.to_string() } else { format!("{} · {}", cell.domain.count, names(document, &cell.domain.tiles, locale)) };
            rows.push(Row::new("search.tiles", text(locale, "Tiles left after propagation", "Kacheln nach der Ausbreitung"), left));
            let step = last_step(cell, locale);
            if !step.is_empty() {
                rows.push(Row::new("search.step", text(locale, "Last step", "Letzter Schritt"), step));
            }
        }
        cells => {
            let count = |holds: fn(&Grid2dSearchCell) -> bool| cells.iter().filter(|cell| holds(cell)).count();
            let capped = |marked: usize, listed: usize, maximum: usize| if listed >= maximum { format!("{} {marked}", text(locale, "at least", "mindestens")) } else { marked.to_string() };
            for (slug, label, value) in [
                ("search.decided", text(locale, "Decided", "Entschieden"), count(|cell| cell.domain.count == 1).to_string()),
                ("search.open", text(locale, "Open", "Offen"), count(|cell| cell.domain.count > 1).to_string()),
                ("search.contradicted", text(locale, "Contradicted", "Widersprüchlich"), count(|cell| cell.domain.count == 0).to_string()),
                ("search.narrowed", text(locale, "Narrowed just now", "Gerade eingegrenzt"), capped(count(|cell| cell.narrowed), live.wave.len(), MAXIMUM_WAVE)),
                ("search.takenBack", text(locale, "Taken back", "Zurückgenommen"), capped(count(|cell| cell.taken_back || cell.contradicted && cell.domain.count > 0), live.undone.len(), MAXIMUM_UNDONE)),
            ] {
                rows.push(Row::new(slug, label, value));
            }
        }
    }
    rows
}

fn cell_sections(document: &Grid2dSnapshot, selected: &[(u32, u32)], commit: Option<&Grid2dInferenceCommit>, live: Option<&Grid2dFillPayload>, locale: Locale) -> (String, Vec<Section>) {
    let consistent = cells::consistent(document);
    let hand = Hand::of(document);
    let domain = |cell: (u32, u32)| consistent.domains.get((cell.1 * document.width + cell.0) as usize);
    let live = live.filter(|live| live.width == document.width && live.height == document.height);
    let solved: std::collections::HashMap<(u32, u32), &str> = match live {
        Some(live) if !live.contradiction => {
            let indices: Vec<u32> = selected.iter().map(|(x, y)| y * document.width + x).collect();
            selected.iter().zip(live.search_cells(&indices)).filter(|(cell, _)| !hand.masked.contains(cell)).filter_map(|(cell, searched)| Some((*cell, document.tiles.get(searched.domain.decided()? as usize)?.id.as_str()))).collect()
        }
        Some(_) => Default::default(),
        None => commit.map(|commit| commit.assignments.iter().map(|(x, y, tile)| ((*x, *y), tile.as_str())).collect()).unwrap_or_default(),
    };
    let mut identity = Vec::new();
    let heading = match selected {
        [cell] => {
            identity.push(Row::new("state", text(locale, "State", "Zustand"), state_name(&hand, domain(*cell), solved.contains_key(cell), *cell, locale)));
            if let Some(tile) = solved.get(cell) {
                let name = document.tiles.iter().find(|candidate| candidate.id == *tile).map_or_else(|| tile.to_string(), tile_name);
                identity.push(Row::new("solved", text(locale, "Solved tile", "Gelöste Kachel"), name));
            }
            if !hand.masked.contains(cell) && domain(*cell).is_some_and(|domain| domain.count == 0) {
                identity.push(Row::new("cause", text(locale, "Cause", "Ursache"), cause(&hand, *cell, locale)));
            }
            identity.push(Row::new("count", text(locale, "Candidates left by the rules", "Nach den Regeln mögliche Kandidaten"), domain(*cell).map_or(0, |domain| domain.count).to_string()));
            let entropy = consistent.entropy.get((cell.1 * document.width + cell.0) as usize).copied().unwrap_or(0.0);
            identity.push(Row::new("entropy", text(locale, "Entropy", "Entropie"), format!("{entropy:.3}")));
            format!("{} ({}, {})", text(locale, "Cell", "Zelle"), cell.0, cell.1)
        }
        _ => {
            let mut states: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
            for cell in selected {
                *states.entry(state_name(&hand, domain(*cell), solved.contains_key(cell), *cell, locale)).or_default() += 1;
            }
            identity.extend(states.into_iter().enumerate().map(|(index, (state, count))| Row::new(format!("state.{index}"), state, count.to_string())));
            format!("{} {}", selected.len(), text(locale, "cells", "Zellen"))
        }
    };
    let mut sections = vec![("identity", heading.clone(), identity)];
    if let Some(live) = live {
        let rows = search_rows(document, live, selected, locale);
        if !rows.is_empty() {
            let title = if live.done { text(locale, "Last solve step", "Letzter Lösungsschritt") } else { text(locale, "Running solve", "Laufende Lösung") };
            sections.push(("search", title.to_string(), rows));
        }
    }
    sections.push(("candidates", candidates_heading(&consistent, locale).to_string(), candidate_rows(document, &consistent, selected, locale)));
    if let [cell] = selected {
        sections.push(("neighbours", text(locale, "Neighbours", "Nachbarn").to_string(), neighbour_rows(document, &consistent, *cell, locale)));
    }
    sections.push(("actions", text(locale, "Actions", "Aktionen").to_string(), selection_actions(locale, !solved.is_empty())));
    (heading, sections)
}

fn rule_row(document: &Grid2dSnapshot, rule: &WfcAdjacencyRule2d, locale: Locale) -> Row {
    let direction = crate::standards::v1::subsets::any::io::text::snapshot::direction_token(rule.direction);
    let toggle = if rule.allowed { text(locale, "Forbid pair", "Paar verbieten") } else { text(locale, "Allow pair", "Paar erlauben") };
    let value = format!("{} · {}", direction_name(rule.direction, locale), if rule.allowed { text(locale, "Allowed", "Erlaubt") } else { text(locale, "Forbidden", "Verboten") });
    Row::new(format!("rule.{}", rule.id), format!("{} → {}", tile_label(document, &rule.tile_a_id), tile_label(document, &rule.tile_b_id)), value)
        .pick(cells::rule_target_id(&rule.id), cells::GRANULARITY_RULE)
        .action("toggle", toggle, "change-rule", vec![("id", rule.id.clone()), ("direction", direction.to_string()), ("allowed", (!rule.allowed).to_string())])
        .action("delete", text(locale, "Delete rule", "Regel löschen"), "delete-rule", vec![("id", rule.id.clone())])
}

fn tile_sections(document: &Grid2dSnapshot, index: usize, locale: Locale) -> Vec<Section> {
    let tile = &document.tiles[index];
    let id = vec![("id", tile.id.clone())];
    let weighted = |weight: f64| vec![("id", tile.id.clone()), ("weight", weight.to_string())];
    let mut weight = Row::new("weight", text(locale, "Weight", "Gewicht"), tile.weight.to_string()).action("more", text(locale, "Heavier (+1)", "Schwerer (+1)"), "change-tile-weight", weighted(tile.weight + 1.0));
    if tile.weight > 1.0 {
        weight = weight.action("less", text(locale, "Lighter (−1)", "Leichter (−1)"), "change-tile-weight", weighted(tile.weight - 1.0));
    }
    let next = SYMMETRIES[(SYMMETRIES.iter().position(|symmetry| *symmetry == tile.symmetry.label()).unwrap_or(0) + 1) % SYMMETRIES.len()];
    let fields = vec![
        Row::new("label", text(locale, "Label", "Bezeichnung"), tile_name(tile)),
        weight,
        Row::new("symmetry", text(locale, "Symmetry", "Symmetrie"), tile.symmetry.label()).action("next", &format!("{} {next}", text(locale, "Change to", "Ändern zu")), "change-tile-symmetry", vec![("id", tile.id.clone()), ("symmetry", next.to_string())]),
        Row::new("media", text(locale, "Media", "Medien"), media_name(&tile.media, locale)),
        Row::new("delete", text(locale, "Tile", "Kachel"), tile.id.clone()).action("run", text(locale, "Delete tile", "Kachel löschen"), "delete-tile", id),
    ];
    let neighbours = cells::allowed_neighbours(document, index).map_or_else(Vec::new, |sides| {
        WfcDirection2d::ALL
            .into_iter()
            .zip(sides)
            .map(|(direction, tiles)| Row::new(format!("side.{}", crate::standards::v1::subsets::any::io::text::snapshot::direction_token(direction)), direction_name(direction, locale), names(document, &tiles, locale)))
            .collect()
    });
    let rules = document.rules.iter().filter(|rule| rule.tile_a_id == tile.id || rule.tile_b_id == tile.id).map(|rule| rule_row(document, rule, locale)).collect();
    vec![
        ("tile", format!("{} {}", text(locale, "Tile", "Kachel"), tile_name(tile)), fields),
        ("sides", text(locale, "Allowed neighbours", "Erlaubte Nachbarn").to_string(), neighbours),
        ("rules", text(locale, "Rules using this tile", "Regeln mit dieser Kachel").to_string(), rules),
    ]
}

fn summary_sections(document: &Grid2dSnapshot, commit: Option<&Grid2dInferenceCommit>, live: Option<&Grid2dFillPayload>, locale: Locale) -> Vec<Section> {
    let consistent = cells::consistent(document);
    let hand = Hand::of(document);
    let yes_no = |flag: bool| if flag { text(locale, "yes", "ja") } else { text(locale, "no", "nein") };
    let open = consistent.domains.iter().filter(|domain| domain.count > 1).count();
    let problem = vec![
        Row::new("size", text(locale, "Grid", "Raster"), format!("{} × {}", document.width, document.height)),
        Row::new("periodic", text(locale, "Wraps horizontally / vertically", "Läuft horizontal / vertikal um"), format!("{} / {}", yes_no(document.periodic_x), yes_no(document.periodic_y))),
        Row::new("tiles", text(locale, "Tiles", "Kacheln"), document.tiles.len().to_string()),
        Row::new("rules", text(locale, "Rules", "Regeln"), document.rules.len().to_string()),
        Row::new("hand", text(locale, "Pinned / restricted / masked", "Angeheftet / eingeschränkt / ausgeblendet"), format!("{} / {} / {}", hand.pinned.len(), hand.restricted.len(), hand.masked.len())),
        Row::new("open", text(locale, "Open cells", "Offene Zellen"), open.to_string()),
        Row::new(
            "consistency",
            text(locale, "Consistency", "Konsistenz"),
            match consistent.contradiction {
                Some(index) => format!("{} ({}, {})", text(locale, "Contradiction at", "Widerspruch bei"), index % document.width.max(1), index / document.width.max(1)),
                None if consistent.unsatisfiable => text(locale, "No solution", "Keine Lösung").to_string(),
                None => text(locale, "No contradiction", "Kein Widerspruch").to_string(),
            },
        ),
    ];
    let running = live.filter(|payload| !payload.done);
    let result = match commit {
        _ if running.is_some() => {
            let decided = running.map_or(0, Grid2dFillPayload::decided_count);
            let total = consistent.domains.len().saturating_sub(hand.masked.len());
            format!("{} · {decided}/{total}", text(locale, "Partly solved", "Teilweise gelöst"))
        }
        Some(commit) if commit.contradiction => text(locale, "Contradiction", "Widerspruch").to_string(),
        Some(commit) => format!("{} {}", commit.assignments.len(), text(locale, "cells decided", "Zellen festgelegt")),
        None if open == 0 && consistent.contradiction.is_none() && !consistent.unsatisfiable => text(locale, "Solved, every cell decided", "Gelöst, jede Zelle festgelegt").to_string(),
        None => text(locale, "Not solved yet", "Noch nicht gelöst").to_string(),
    };
    let keepable = commit.is_some_and(|commit| !commit.contradiction && !commit.assignments.is_empty());
    let mut run = vec![
        Row::new("result", text(locale, "Last solve", "Letzte Lösung"), result),
        Row::new("solve", text(locale, "Solve the whole grid", "Ganzes Raster lösen"), "").action("run", text(locale, "Solve", "Lösen"), "solve", Vec::new()),
        Row::new("keep-all", text(locale, "Keep the shown tiles as pins", "Gezeigte Kacheln als Anheftungen behalten"), "Shift+K").action("run", text(locale, "Keep", "Behalten"), "keep-preview", Vec::new()),
        Row::new("select-all", text(locale, "Select every cell", "Alle Zellen auswählen"), "").action("run", text(locale, "Select", "Auswählen"), "select-all-cells", Vec::new()),
    ];
    run.retain(|row| keepable || !row.key.ends_with(".keep-all"));
    vec![("problem", text(locale, "Problem", "Problem").to_string(), problem), ("run", text(locale, "Solve", "Lösen").to_string(), run), ("legend", text(locale, "Reading the grid", "Das Raster lesen").to_string(), legend_rows(locale))]
}

/// 🗝️ What every mark of the board means, one row per kind.
fn legend_rows(locale: Locale) -> Vec<Row> {
    let row = |key: &str, shape: (&'static str, &'static str), meaning: (&'static str, &'static str)| Row::new(format!("legend.{key}"), text(locale, shape.0, shape.1), text(locale, meaning.0, meaning.1));
    vec![
        row("open", ("Slate cell", "Schiefergraue Zelle"), ("Open: several tiles may still go here", "Offen: hier passen noch mehrere Kacheln")),
        row("decided", ("Tile filling the cell", "Kachel füllt die Zelle"), ("Decided: one tile is left", "Festgelegt: eine Kachel bleibt")),
        row("candidates", ("Small tiles side by side", "Kleine Kacheln nebeneinander"), ("Preview of the tiles still possible, when zoomed in", "Vorschau der noch möglichen Kacheln, beim Hineinzoomen")),
        row("count", ("Number", "Zahl"), ("How many tiles are still possible", "Wie viele Kacheln noch möglich sind")),
        row("pinned", ("Filled corner on blue", "Gefüllte Ecke auf Blau"), ("Pinned to one tile", "An eine Kachel angeheftet")),
        row("restricted", ("Two corner strokes on violet", "Zwei Eckstriche auf Violett"), ("Restricted to some tiles", "Auf einige Kacheln eingeschränkt")),
        row("masked", ("White cross on dark red", "Weißes Kreuz auf Dunkelrot"), ("Masked: not part of the grid", "Ausgeblendet: nicht Teil des Rasters")),
        row("contradiction", ("Red cross and frame", "Rotes Kreuz mit Rahmen"), ("Contradiction: no tile fits", "Widerspruch: keine Kachel passt")),
        row("takenBack", ("Dashed red frame", "Gestrichelter roter Rahmen"), ("Contradicted, taken back: tiles are possible again", "Widerspruch, zurückgenommen: Kacheln sind wieder möglich")),
        row("undone", ("Dashed red diagonal", "Gestrichelte rote Diagonale"), ("A choice was just taken back", "Eine Wahl wurde gerade zurückgenommen")),
        row("narrowed", ("Dotted cyan frame", "Gepunkteter türkiser Rahmen"), ("Tiles were just narrowed", "Kacheln wurden gerade eingegrenzt")),
        row("active", ("Dashed cyan frame", "Gestrichelter türkiser Rahmen"), ("The search is choosing this cell now", "Die Suche wählt gerade diese Zelle")),
        row("selected", ("Yellow frame", "Gelber Rahmen"), ("Selected", "Ausgewählt")),
    ]
}

/// 🪟️ The body for the current selection: cells first, else the last picked tile or rule, else the summary.
pub fn render(document: &Grid2dSnapshot, view: &ViewModel, selected: &[String], commit: Option<&Grid2dInferenceCommit>, live: Option<&Grid2dFillPayload>) -> UiAssemblyResult<BuiltNode> {
    let locale = view.locale;
    let cells = cells::selected_cells(document, selected);
    let tile = selected.iter().rev().filter_map(|id| id.strip_prefix("tile:")).find_map(|id| document.tiles.iter().position(|tile| tile.id == id));
    let rule = selected.iter().rev().filter_map(|id| id.strip_prefix("rule:")).find_map(|id| document.rules.iter().find(|rule| rule.id == id));
    let sections = match (cells.is_empty(), tile, rule) {
        (false, ..) => cell_sections(document, &cells, commit, live, locale).1,
        (true, Some(index), _) => tile_sections(document, index, locale),
        (true, None, Some(rule)) => vec![("rule", format!("{} {}", text(locale, "Rule", "Regel"), rule.id), vec![rule_row(document, rule, locale)])],
        (true, None, None) => summary_sections(document, commit, live, locale),
    };
    let windows = TreeWindows::for_body(view, BODY_KEY);
    let mut panel = PanelTreeBuilder::new(ROOT)?;
    for (slug, heading, rows) in &sections {
        panel = panel.window_section(&windows, &format!("{ROOT}.{slug}"), Some(ui_label(UiText::clipped(heading).as_str())?), true, rows, Row::build)?;
    }
    panel.interaction_domain(WFC_GRID2D_CONTROLLER_ID, cells::DOMAIN)?.build()
}

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
