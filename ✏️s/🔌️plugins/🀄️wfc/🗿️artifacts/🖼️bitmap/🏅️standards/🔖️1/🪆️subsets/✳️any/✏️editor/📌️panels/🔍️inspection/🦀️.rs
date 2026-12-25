//! 🔍️ The bitmap inspector on the framework's Details tab: one output pixel, several pixels, a palette colour or a sample
//! pixel, and with nothing selected the problem, its run and the patterns learned from the sample. Every state is written
//! out in words, and every button dispatches the ordinary document command for the shared selection.

use crate::editor::bitmap::commands::pin_solution::excluded_pins;
use crate::editor::bitmap::modes::edit::tools::fill::{BitmapFillFolds, BitmapSearchCell, BitmapSearchView};
use crate::editor::bitmap::modes::edit::windows::output::board::LEGEND;
use crate::editor::bitmap::transient::BitmapTransient;
use crate::editor::bitmap::{interaction, propagation};
use crate::inferences::{bitmap_color_shares, domain_entropy, BitmapColorShare, BitmapPropagation};
use crate::protocol::DomainSelection;
use crate::schema::snapshot::{restricted_colors, BitmapColor, BitmapPixel};
use crate::BitmapSnapshot;
use semio_plugin::{Buildable, BuiltNode, HasChildren, PanelGroup, PanelTabDefinition, PanelTabKind, PanelTreeBuilder, PluginAssemblyError, TreeWindows, UiAssemblyResult, UiText, UiValue, ViewModel, FRAMEWORK_PANEL_TAB_INSPECTION_ID, FRAMEWORK_PANEL_TAB_INSPECTION_LABEL};
use semio_s_plugin_wfc_engine::ids::PatternId;
use semio_ui_contract::{HasBase, Label};
use semio_ui_locale::{Locale, LocalizedLabel};
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

pub const WFC_BITMAP_BODY_INSPECTION: &str = "wfc.bitmap.inspection";
const ROOT: &str = "wfc-bitmap-inspector";
const CONTROLLER: &str = super::artifact::WFC_BITMAP_CONTROLLER_ID;
/// ✂️ The most selected pixels whose candidates are merged row by row.
const MERGED_MAXIMUM: usize = 4_096;
/// 🗝️ The section that starts collapsed.
const LEGEND_SECTION: &str = "legend";

pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_INSPECTION_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_INSPECTION_LABEL, "Inspektion"),
        group: PanelGroup::Details,
        body_key: Some(WFC_BITMAP_BODY_INSPECTION.into()),
        children: Vec::new(),
    }
}

//#region 🔖️Rows
/// 🎛️ One button of a row and the command it dispatches.
struct Button {
    slug: String,
    label: String,
    command: &'static str,
    color: Option<u32>,
    colors: Option<Vec<u32>>,
}

/// 📇️ One inspector row before it becomes a tree item.
struct Row {
    key: String,
    label: String,
    value: String,
    granularity: Option<&'static str>,
    buttons: Vec<Button>,
}

impl Row {
    fn new(key: impl AsRef<str>, label: impl Into<String>, value: impl Into<String>) -> Self {
        Self { key: format!("{ROOT}.{}", key.as_ref()), label: label.into(), value: value.into(), granularity: None, buttons: Vec::new() }
    }

    fn pick(mut self, target: String, granularity: &'static str) -> Self {
        self.key = target;
        self.granularity = Some(granularity);
        self
    }

    fn button(mut self, slug: impl Into<String>, label: impl Into<String>, command: &'static str, color: Option<u32>, colors: Option<Vec<u32>>) -> Self {
        self.buttons.push(Button { slug: slug.into(), label: label.into(), command, color, colors });
        self
    }

    fn build(&self) -> UiAssemblyResult<BuiltNode> {
        let mut builder = semio_ui_contract::tree_item(ui_label(&self.label)?).try_id(self.key.clone()).map_err(|_| capacity())?;
        if !self.value.is_empty() {
            builder = builder.description(UiText::clipped(&self.value));
        }
        for button in &self.buttons {
            let target = semio_plugin::ActionFactory::new(CONTROLLER).action(button.command, Some(arguments(button)?))?;
            let child = semio_ui_contract::tree_item(ui_label(&button.label)?).try_id(format!("{}.{}", self.key, button.slug)).map_err(|_| capacity())?.target(semio_plugin::activation_target(target)?).try_build().map_err(|_| capacity())?;
            builder = builder.try_child(child).map_err(|_| capacity())?;
        }
        let mut node = builder.try_build().map_err(|_| capacity())?;
        if let (Some(granularity), semio_plugin::Component::TreeItem(props)) = (self.granularity, &mut node.component) {
            props.granularity = Some(ui_text(granularity)?);
        }
        Ok(node)
    }
}

fn capacity() -> PluginAssemblyError {
    PluginAssemblyError::new("ui.fixed-capacity", "wfc bitmap inspector admission failed / Der Bitmap-Inspektor wurde nicht angenommen")
}

fn ui_label(value: &str) -> UiAssemblyResult<Label> {
    Label::try_from(value.to_string()).map_err(|_| capacity())
}

fn ui_text(value: &str) -> UiAssemblyResult<UiText> {
    UiText::try_from_str(value).ok_or_else(capacity)
}

/// 🧳️ The argument map of one button; keys are admitted in ascending order only.
fn arguments(button: &Button) -> UiAssemblyResult<UiValue> {
    let mut builder = semio_plugin::UiMapBuilder::try_new().ok_or_else(capacity)?;
    if let Some(color) = button.color {
        builder.push("color".to_owned(), UiValue::Number(f64::from(color))).map_err(|_| capacity())?;
    }
    if let Some(colors) = &button.colors {
        let mut list = semio_plugin::UiListBuilder::try_new().ok_or_else(capacity)?;
        for color in colors {
            list.push(UiValue::Number(f64::from(*color))).map_err(|_| capacity())?;
        }
        builder.push("colors".to_owned(), UiValue::List(list.finish())).map_err(|_| capacity())?;
    }
    Ok(UiValue::Map(builder.finish()))
}

/// 🗂️ One inspector section: a stable slug, its heading and its rows.
type Section = (&'static str, String, Vec<Row>);
//#endregion 🔖️Rows

//#region 🔖️Facts
/// 🧠️ What the inspector reads: the document, what the current preview shows of it and what each pixel can still be.
struct Facts<'a> {
    document: &'a BitmapSnapshot,
    shown: Option<Vec<Option<u32>>>,
    found: Option<Rc<BitmapPropagation>>,
    contradiction: bool,
    search: Option<BitmapSearchView>,
    locale: Locale,
}

impl Facts<'_> {
    fn text(&self, en: &'static str, de: &'static str) -> &'static str {
        match self.locale {
            Locale::En => en,
            Locale::De => de,
        }
    }

    fn index(&self, cell: BitmapPixel) -> usize {
        cell.y as usize * self.document.output.width as usize + cell.x as usize
    }

    fn color_name(&self, color: u32) -> String {
        match self.document.input.palette.get(color as usize) {
            Some(BitmapColor { r, g, b, .. }) => format!("{} {color} (#{r:02x}{g:02x}{b:02x})", self.text("Colour", "Farbe")),
            None => format!("{} {color}", self.text("Colour", "Farbe")),
        }
    }

    fn shares(&self, cell: BitmapPixel) -> Vec<BitmapColorShare> {
        let Some(found) = &self.found else { return Vec::new() };
        found.domains.get(self.index(cell)).map_or_else(Vec::new, |domain| bitmap_color_shares(&found.model, &found.decoder, domain))
    }

    fn pin(&self, cell: BitmapPixel) -> Option<u32> {
        self.document.pinned.iter().find(|pin| pin.x == cell.x && pin.y == cell.y).map(|pin| pin.color)
    }

    fn state(&self, cell: BitmapPixel) -> &'static str {
        let empty = self.found.as_ref().and_then(|found| found.domains.get(self.index(cell))).is_some_and(|domain| domain.count_ones() == 0);
        if empty {
            self.text("Contradiction", "Widerspruch")
        } else if self.pin(cell).is_some() {
            self.text("Pinned", "Angeheftet")
        } else if self.shown.as_ref().is_some_and(|shown| shown.get(self.index(cell)).copied().flatten().is_some()) {
            self.text("Collapsed", "Kollabiert")
        } else if restricted_colors(&self.document.restricted, cell.x, cell.y).next().is_some() {
            self.text("Restricted", "Eingeschränkt")
        } else {
            self.text("Open", "Offen")
        }
    }
}
//#endregion 🔖️Facts

//#region 🔖️Search
/// 🌊️ What the last search step did to one pixel, each sign with its words. A contradiction the search has already rewound says so
/// and how many colours are possible again, so that it never contradicts the listed colours.
fn last_step(facts: &Facts<'_>, cell: &BitmapSearchCell) -> String {
    let contradiction = cell.contradicted.then(|| match &cell.colors {
        Some(colors) if colors.is_empty() => facts.text("⚠ no colour fits", "⚠ keine Farbe passt").to_owned(),
        Some(colors) => format!("{} · {} {}", facts.text("⚠ contradicted, taken back", "⚠ Widerspruch, zurückgenommen"), colors.len(), facts.text("possible again", "wieder möglich")),
        None => facts.text("⚠ contradicted, taken back", "⚠ Widerspruch, zurückgenommen").to_owned(),
    });
    let others = [
        (cell.active, facts.text("▶ being decided", "▶ wird entschieden")),
        (cell.narrowed, facts.text("≈ narrowed just now", "≈ gerade eingegrenzt")),
        (cell.taken_back && !cell.contradicted, facts.text("↶ taken back", "↶ zurückgenommen")),
    ];
    contradiction.into_iter().chain(others.into_iter().filter_map(|(holds, words)| holds.then(|| words.to_owned()))).collect::<Vec<_>>().join(" · ")
}

/// 🕳️ Whether the pixel has no colour left now; one the search has already given its colours back is open again.
fn emptied(cell: &BitmapSearchCell) -> bool {
    cell.colors.as_ref().is_some_and(Vec::is_empty)
}

fn search_state(facts: &Facts<'_>, cell: &BitmapSearchCell) -> &'static str {
    if emptied(cell) {
        facts.text("Contradicted", "Widersprüchlich")
    } else if cell.decided.is_some() {
        facts.text("Decided by the search", "In der Suche entschieden")
    } else {
        facts.text("Open", "Offen")
    }
}

/// 🔭️ The running solve of the selected pixels: one pixel in full, several as counts.
fn search_rows(facts: &Facts<'_>, search: &BitmapSearchView) -> Vec<Row> {
    let mut rows = Vec::new();
    match search.cells.as_slice() {
        [cell] => {
            rows.push(Row::new("search.state", facts.text("State", "Zustand"), search_state(facts, cell)));
            if let Some(color) = cell.decided {
                rows.push(Row::new("search.color", facts.text("Colour", "Farbe"), facts.color_name(u32::from(color))));
            }
            if let Some(colors) = &cell.colors {
                let names = colors.iter().map(|color| facts.color_name(*color)).collect::<Vec<_>>().join(", ");
                rows.push(Row::new("search.colors", facts.text("Colours left after propagation", "Farben nach der Ausbreitung"), format!("{} · {names}", colors.len())));
            }
            let step = last_step(facts, cell);
            if !step.is_empty() {
                rows.push(Row::new("search.step", facts.text("Last step", "Letzter Schritt"), step));
            }
        }
        cells => {
            let contradicted = cells.iter().filter(|cell| emptied(cell)).count();
            let decided = cells.iter().filter(|cell| !emptied(cell) && cell.decided.is_some()).count();
            for (key, label, count) in [
                ("search.decided", facts.text("Decided", "Entschieden"), decided),
                ("search.open", facts.text("Open", "Offen"), cells.len() - decided - contradicted),
                ("search.contradicted", facts.text("Contradicted", "Widersprüchlich"), contradicted),
                ("search.narrowed", facts.text("Narrowed just now", "Gerade eingegrenzt"), cells.iter().filter(|cell| cell.narrowed).count()),
                ("search.takenBack", facts.text("Taken back", "Zurückgenommen"), cells.iter().filter(|cell| cell.taken_back).count()),
            ] {
                rows.push(Row::new(key, label, count.to_string()));
            }
        }
    }
    rows
}
//#endregion 🔖️Search

//#region 🔖️Pixels
fn run_row(key: &str, label: &'static str, command: &'static str) -> Row {
    Row::new(key, label, "").button("run", label, command, None, None)
}

fn keep_row(facts: &Facts<'_>) -> Row {
    run_row("keep", facts.text("Keep result", "Ergebnis übernehmen"), "keep-preview")
}

fn action_rows(facts: &Facts<'_>, cells: &[BitmapPixel]) -> Vec<Row> {
    let solved = facts.search.as_ref().is_some_and(|search| search.decided > 0) || facts.shown.as_ref().is_some_and(|shown| cells.iter().any(|cell| shown.get(facts.index(*cell)).copied().flatten().is_some()));
    let collapse = run_row("collapse", facts.text("Collapse selected", "Auswahl kollabieren"), "collapse-selected");
    let release = run_row("release", facts.text("Release pins and restrictions", "Anheftungen und Einschränkungen lösen"), "release-cells");
    [Some(collapse), (solved && !facts.contradiction).then(|| keep_row(facts)), Some(release)].into_iter().flatten().collect()
}

/// ☑️ Every palette colour as a candidate of the selected pixels, with the pin and the restriction toggle acting on all of them.
fn candidate_rows(facts: &Facts<'_>, cells: &[BitmapPixel]) -> Vec<Row> {
    let all: BTreeSet<u32> = (0..facts.document.input.palette.len() as u32).collect();
    let held = |cell: &BitmapPixel| restricted_colors(&facts.document.restricted, cell.x, cell.y).collect::<Vec<_>>();
    let shared = cells.first().map(&held).filter(|first| !first.is_empty() && cells.iter().all(|cell| held(cell) == *first));
    let restriction: BTreeSet<u32> = shared.map_or_else(|| all.clone(), |colors| colors.into_iter().collect());
    let mut possible: BTreeMap<u32, (usize, f64, u32)> = BTreeMap::new();
    for (at, cell) in cells.iter().take(MERGED_MAXIMUM).enumerate() {
        match facts.search.as_ref().and_then(|search| search.cells.get(at)?.colors.as_ref()) {
            Some(left) => left.iter().for_each(|color| possible.entry(*color).or_default().0 += 1),
            None => {
                for share in facts.shares(*cell) {
                    let row = possible.entry(share.color).or_default();
                    row.0 += 1;
                    row.1 += share.share;
                    row.2 = row.2.max(share.patterns);
                }
            }
        }
    }
    all.iter()
        .map(|color| {
            let excluding = excluded_pins(facts.document, cells.iter().map(|cell| (cell.x, cell.y, *color)));
            let value = match possible.get(color) {
                _ if excluding > 0 && cells.len() == 1 => facts.text("Excluded by restriction", "Durch Einschränkung ausgeschlossen").to_owned(),
                _ if excluding > 0 => format!("{} {excluding}/{}", facts.text("Excluded in", "Ausgeschlossen in"), cells.len()),
                None => facts.text("Not possible here", "Hier nicht möglich").to_owned(),
                Some(_) if cells.len() == 1 && facts.search.is_some() => facts.text("Still possible", "Noch möglich").to_owned(),
                Some((_, share, patterns)) if cells.len() == 1 => format!("{:.0} % · {patterns} {}", share * 100.0, facts.text("patterns", "Muster")),
                Some((count, ..)) => format!("{} {count}/{}", facts.text("Candidate in", "Kandidat in"), cells.len()),
            };
            let mut row = Row::new(format!("candidate.{color}"), facts.color_name(*color), value);
            if excluding == 0 {
                row = row.button("pin", facts.text("Pin", "Anheften"), "pin-cells", Some(*color), None);
            }
            let mut toggled = restriction.clone();
            if !toggled.remove(color) {
                toggled.insert(*color);
            }
            if !toggled.is_empty() {
                let label = if restriction.contains(color) { facts.text("Rule out", "Ausschließen") } else { facts.text("Allow again", "Wieder zulassen") };
                row = row.button("toggle", label, "restrict-cells", None, Some(toggled.into_iter().collect()));
            }
            row
        })
        .collect()
}

/// 🏷️ Says what the candidate list is computed from: the whole output, not only the neighbouring pixels.
fn candidates_heading(facts: &Facts<'_>) -> &'static str {
    if facts.found.is_some() {
        facts.text("Colours after propagation", "Farben nach der Ausbreitung")
    } else {
        facts.text("Colours", "Farben")
    }
}

fn neighbour_rows(facts: &Facts<'_>, cell: BitmapPixel) -> Vec<Row> {
    let (width, height) = (i64::from(facts.document.output.width), i64::from(facts.document.output.height));
    [(-1, 0, "Left", "Links"), (1, 0, "Right", "Rechts"), (0, -1, "Above", "Darüber"), (0, 1, "Below", "Darunter")]
        .into_iter()
        .filter_map(|(dx, dy, en, de)| {
            let (mut x, mut y) = (i64::from(cell.x) + dx, i64::from(cell.y) + dy);
            if facts.document.output.periodic {
                (x, y) = (x.rem_euclid(width), y.rem_euclid(height));
            }
            if x < 0 || y < 0 || x >= width || y >= height || (x, y) == (i64::from(cell.x), i64::from(cell.y)) {
                return None;
            }
            let next = BitmapPixel { x: x as u32, y: y as u32 };
            let value = format!("({x}, {y}) · {} · {} {}", facts.state(next), facts.shares(next).len(), facts.text("candidates", "Kandidaten"));
            Some(Row::new(format!("neighbour.{en}"), facts.text(en, de), value).pick(interaction::pixel_id(next.x, next.y), interaction::GRANULARITY_PIXEL))
        })
        .collect()
}

/// 🧩️ The selected pixels. While a run is shown its own rows replace the ones computed from the document, so the panel
/// never tells two states of one pixel.
fn pixel_sections(facts: &Facts<'_>, cells: &[BitmapPixel]) -> Vec<Section> {
    let mut identity = Vec::new();
    let heading = match cells {
        [cell] => {
            identity.push(Row::new("state", facts.text("State", "Zustand"), facts.state(*cell)));
            if let Some(color) = facts.shown.as_ref().and_then(|shown| shown.get(facts.index(*cell)).copied().flatten()).or_else(|| facts.pin(*cell)) {
                identity.push(Row::new("color", facts.text("Shown colour", "Gezeigte Farbe"), facts.color_name(color)));
            }
            identity.push(Row::new("count", facts.text("Candidate colours left", "Verbleibende Farben"), facts.shares(*cell).len().to_string()));
            if let Some((found, domain)) = facts.found.as_ref().and_then(|found| Some((found, found.domains.get(facts.index(*cell))?))) {
                identity.push(Row::new("patterns", facts.text("Patterns left", "Verbleibende Muster"), format!("{} / {}", domain.count_ones(), found.model.pattern_count())));
                identity.push(Row::new("entropy", facts.text("Entropy", "Entropie"), format!("{:.3}", domain_entropy(&found.model, domain))));
            }
            format!("{} ({}, {})", facts.text("Pixel", "Pixel"), cell.x, cell.y)
        }
        _ => {
            let mut states: BTreeMap<&str, usize> = BTreeMap::new();
            for cell in cells.iter().take(MERGED_MAXIMUM) {
                *states.entry(facts.state(*cell)).or_default() += 1;
            }
            identity.extend(states.into_iter().enumerate().map(|(index, (state, count))| Row::new(format!("state.{index}"), state, count.to_string())));
            format!("{} {}", cells.len(), facts.text("pixels", "Pixel"))
        }
    };
    if let Some(search) = &facts.search {
        identity = search_rows(facts, search);
    }
    let mut sections = vec![("identity", heading, identity), ("actions", facts.text("Actions", "Aktionen").to_owned(), action_rows(facts, cells)), ("candidates", candidates_heading(facts).to_owned(), candidate_rows(facts, cells))];
    if let ([cell], None) = (cells, &facts.search) {
        sections.push(("neighbours", facts.text("Neighbours", "Nachbarn").to_owned(), neighbour_rows(facts, *cell)));
    }
    sections
}
//#endregion 🔖️Pixels

//#region 🔖️Palette and Sample
fn color_sections(facts: &Facts<'_>, colors: &[u32]) -> Vec<Section> {
    let indices = facts.document.input.indices().unwrap_or_default();
    let rows = colors
        .iter()
        .filter_map(|color| Some((*color, facts.document.input.palette.get(*color as usize)?)))
        .map(|(color, value)| {
            let used = indices.iter().filter(|index| u32::from(**index) == color).count();
            let pinned = facts.document.pinned.iter().filter(|pin| pin.color == color).count();
            Row::new(format!("color.{color}"), facts.color_name(color), format!("rgba({}, {}, {}, {}) · {used} {} · {pinned} {}", value.r, value.g, value.b, value.a, facts.text("sample pixels", "Vorlagenpixel"), facts.text("pinned", "angeheftet")))
        })
        .collect();
    vec![("colors", facts.text("Palette colours", "Palettenfarben").to_owned(), rows)]
}

fn sample_sections(facts: &Facts<'_>, samples: &[(u32, u32)]) -> Vec<Section> {
    let indices = facts.document.input.indices().unwrap_or_default();
    let rows = samples
        .iter()
        .filter_map(|&(x, y)| {
            let color = *indices.get((y * facts.document.input.width + x) as usize)?;
            (x < facts.document.input.width).then(|| Row::new(format!("sample.{x}.{y}"), format!("({x}, {y})"), facts.color_name(u32::from(color))).pick(interaction::sample_id(x, y), interaction::GRANULARITY_SAMPLE))
        })
        .collect();
    vec![("samples", facts.text("Sample pixels", "Vorlagenpixel").to_owned(), rows)]
}

fn problem_sections(facts: &Facts<'_>) -> Vec<Section> {
    let document = facts.document;
    let yes = |flag: bool| if flag { facts.text("yes", "ja") } else { facts.text("no", "nein") };
    let cells = (document.output.width as usize) * (document.output.height as usize);
    let previewed = facts.shown.as_ref().map_or(0, |shown| shown.iter().flatten().count());
    let decided = match &facts.search {
        Some(search) => search.decided,
        None if document.pinned.len() == cells => cells,
        None => previewed,
    };
    let status = if facts.contradiction || facts.found.as_ref().is_some_and(|found| found.contradiction.is_some()) {
        facts.text("Contradiction", "Widerspruch")
    } else if decided == cells {
        facts.text("Solved", "Gelöst")
    } else if decided > 0 {
        facts.text("Partly solved", "Teilweise gelöst")
    } else {
        facts.text("Not solved", "Nicht gelöst")
    };
    let mut problem = vec![
        Row::new("sample", facts.text("Sample", "Vorlage"), format!("{} × {} · {} {}", document.input.width, document.input.height, document.input.palette.len(), facts.text("colours", "Farben"))),
        Row::new("output", facts.text("Output", "Ausgabe"), format!("{} × {} · {} {}", document.output.width, document.output.height, facts.text("periodic", "periodisch"), yes(document.output.periodic))),
        Row::new("model", facts.text("Model", "Modell"), format!("N = {} · {} {} · {} {}", document.model.pattern_size, facts.text("symmetry", "Symmetrie"), document.model.symmetry, facts.text("periodic sample", "periodische Vorlage"), yes(document.model.periodic_input))),
        Row::new("status", facts.text("Run", "Lauf"), format!("{status} · {decided}/{cells}")),
        Row::new("pins", facts.text("Pinned pixels", "Angeheftete Pixel"), document.pinned.len().to_string()),
        Row::new("restrictions", facts.text("Restriction entries", "Einschränkungseinträge"), document.restricted.len().to_string()),
    ];
    if facts.contradiction || facts.found.as_ref().is_some_and(|found| found.contradiction.is_some()) {
        problem.push(Row::new("contradiction", facts.text("Cause", "Ursache"), facts.text("No colouring fits: release or change pins and restrictions", "Keine Färbung passt: Anheftungen und Einschränkungen lösen oder ändern")));
    }
    if let Some(search) = &facts.search {
        problem.push(Row::new("search.progress", facts.text("Running solve", "Laufende Lösung"), format!("{} {}/{}", facts.text("decided", "entschieden"), search.decided, search.total)));
    }
    let mut patterns = Vec::new();
    if let Some(found) = &facts.found {
        let weights = found.model.weights();
        let total: f64 = (0..found.model.pattern_count()).map(|pattern| weights.w(PatternId::from_index(pattern))).sum();
        let size = found.decoder.window();
        for pattern in 0..found.model.pattern_count() {
            let id = PatternId::from_index(pattern);
            let tiles: Vec<u32> = found.decoder.window_of(id).iter().map(|tile| tile.get()).collect();
            let rows = tiles.chunks(size.max(1)).map(|row| row.iter().map(u32::to_string).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join(" / ");
            let weight = weights.w(id);
            patterns.push(Row::new(format!("pattern.{pattern}"), format!("{} {pattern}", facts.text("Pattern", "Muster")), format!("{rows} · {} {weight} · {:.1} %", facts.text("frequency", "Häufigkeit"), weight / total.max(f64::MIN_POSITIVE) * 100.0)));
        }
    }
    let legend = LEGEND.iter().map(|row| Row::new(format!("legend.{}", row.key), facts.text(row.shape[0], row.shape[1]), facts.text(row.meaning[0], row.meaning[1]))).collect();
    let mut sections = vec![("problem", facts.text("Problem", "Aufgabe").to_owned(), problem), ("patterns", facts.text("Extracted patterns", "Extrahierte Muster").to_owned(), patterns), (LEGEND_SECTION, facts.text("Reading the grid", "Das Raster lesen").to_owned(), legend)];
    if facts.search.as_ref().map_or(previewed, |search| search.decided) > 0 && !facts.contradiction {
        sections.insert(0, ("actions", facts.text("Actions", "Aktionen").to_owned(), vec![keep_row(facts)]));
    }
    sections
}
//#endregion 🔖️Palette and Sample

//#region 🔖️Render
/// 🪟️ Every section is windowed; the tree shares the `cell` domain, so its rows select the same things as the canvases.
pub fn render(document: &BitmapSnapshot, transient: &BitmapTransient, revision: Option<[u8; 32]>, kept: Option<Vec<Option<u32>>>, run: Option<semio_framework_tool_run::ToolRunId>, selection: Option<&DomainSelection>, view: &ViewModel) -> UiAssemblyResult<BuiltNode> {
    let shown = kept.or_else(|| propagation::shown_assignment(document, transient, revision));
    let found = propagation::candidates(document, shown.as_deref(), revision);
    let pixels = interaction::selected_pixels(document, selection);
    let indices: Vec<u32> = pixels.iter().take(MERGED_MAXIMUM).map(|cell| cell.y * document.output.width + cell.x).collect();
    let search = run.and_then(|run| BitmapFillFolds::inspect(run, &indices));
    let facts = Facts { document, shown, found, contradiction: transient.contradiction, search, locale: view.locale };
    let samples = interaction::selected_samples(selection);
    let colors = interaction::selected_colors(selection);
    let sections = if !pixels.is_empty() {
        pixel_sections(&facts, &pixels)
    } else if !samples.is_empty() {
        sample_sections(&facts, &samples)
    } else if !colors.is_empty() {
        color_sections(&facts, &colors)
    } else {
        problem_sections(&facts)
    };
    let windows = TreeWindows::for_body(view, WFC_BITMAP_BODY_INSPECTION);
    let mut tree = PanelTreeBuilder::new(ROOT)?;
    for (slug, heading, rows) in &sections {
        tree = tree.window_section(&windows, &format!("{ROOT}.{slug}"), Some(ui_label(heading)?), *slug != LEGEND_SECTION, rows, Row::build)?;
    }
    tree.interaction_domain(CONTROLLER, interaction::DOMAIN)?.build()
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
