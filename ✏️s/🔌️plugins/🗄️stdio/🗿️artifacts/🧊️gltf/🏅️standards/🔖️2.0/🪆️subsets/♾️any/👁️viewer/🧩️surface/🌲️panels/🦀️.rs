//! 🌲️ The outliner and the findings-and-statistics bodies, shared by the editor and the read-only viewer.

use super::config::GltfViewConfig;
use super::view::{concealed_of, folded_of, isolated_of, PRESETS, VIEW_CHOICES};
use super::{cache, entity_index, outline, text, DOMAIN, GRANULARITY};
use semio_plugin::plugin_app_close_prelude::{InputKind, Trigger};
use semio_plugin::{tree_item_desc, tree_item_with_action, ActionFactory, BuiltNode, Buildable, HasBase, HasChildren, PanelTreeBuilder, PluginAssemblyError, TreeWindows, UiAssemblyResult, UiText};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::GltfSeverity;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot;
use semio_ui_contract as ui;
use semio_ui_locale::Locale;

fn full() -> PluginAssemblyError {
    PluginAssemblyError::new("ui.fixed-capacity", "gltf panel admission failed")
}

/// 🏷️ Admits one localized or document text as a label.
pub fn label(value: &str) -> UiAssemblyResult<ui::Label> {
    let mut end = value.len().min(200);
    while !value.is_char_boundary(end) {
        end -= 1;
    }
    ui::Label::try_from(&value[..end]).map_err(|_| full())
}

/// 📏️ The most bytes a text control takes; longer values are shown clipped and edited in the source window.
pub const LONG_VALUE: usize = 480;

/// ✂️ The longest prefix of at most `limit` bytes.
pub fn clipped(value: &str, limit: usize) -> &str {
    let mut end = value.len().min(limit);
    while !value.is_char_boundary(end) {
        end -= 1;
    }
    &value[..end]
}

fn text_of_long_value(bytes: usize) -> String {
    format!("{bytes} B · JSON")
}

/// ✍️ A row that dispatches `action` with `args` and the typed `value`: a typed text or number applies once on Enter or when the field loses
/// focus and Escape drops the draft; a colour previews live and is one undo step per press.
pub fn input_row(id: &str, caption: &str, kind: InputKind, value: &str, controller: &'static str, action: &str, args: Option<semio_plugin::UiValue>) -> UiAssemblyResult<BuiltNode> {
    field_row(id, caption, kind, value, controller, action, args, matches!(kind, InputKind::Text | InputKind::Number))
}

/// 🔎️ A text row that dispatches on every keystroke, for a filter that changes nothing but the view.
pub fn filter_row(id: &str, caption: &str, value: &str, controller: &'static str, action: &str) -> UiAssemblyResult<BuiltNode> {
    field_row(id, caption, InputKind::Text, value, controller, action, None, false)
}

#[expect(clippy::too_many_arguments, reason = "one control and the command it dispatches")]
fn field_row(id: &str, caption: &str, kind: InputKind, value: &str, controller: &'static str, action: &str, args: Option<semio_plugin::UiValue>, on_commit: bool) -> UiAssemblyResult<BuiltNode> {
    if value.len() > LONG_VALUE {
        return tree_item_desc(id, label(&format!("{caption}: {}…", clipped(value, 120)))?, Some(text_of_long_value(value.len())));
    }
    let (action, args) = ActionFactory::new(controller).action(action, args)?;
    let mut input = ui::input(kind).value(UiText::try_from_str(value).ok_or_else(full)?).try_id(format!("{id}.input")).map_err(|_| full())?;
    let trigger = if on_commit { Trigger::Commit } else { Trigger::Change };
    if on_commit {
        input = input.commit(UiText::try_from_str("blur").ok_or_else(full)?);
    }
    input = match args {
        Some(args) => input.try_on_with(trigger, action, args),
        None => input.try_on(trigger, action),
    }
    .map_err(|_| full())?;
    let caption = label(caption)?;
    let mut input = input.try_build().map_err(|_| full())?;
    input.accessibility.label = Some(caption.clone());
    ui::tree_item(caption).try_id(id).map_err(|_| full())?.try_child(input).map_err(|_| full())?.try_build().map_err(|_| full())
}

#[cfg(test)]
#[test]
fn input_accessible_name_matches_its_visible_caption() {
    let labels: Vec<serde_json::Value> = serde_json::from_str(include_str!("🧪️tests/🔣️labels.json")).unwrap();
    for row in labels {
        let caption = row["caption"].as_str().unwrap();
        let input = input_row("fixture", caption, InputKind::Text, "", "gltf", "gltfAppendRotationTrack", None).unwrap();
        assert_eq!(input.children.iter().next().unwrap().accessibility.label, Some(label(caption).unwrap()), "{}", row["locale"]);
    }
}

#[cfg(test)]
#[test]
fn every_outliner_control_has_an_accessible_name() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    fn check(node: &BuiltNode, controls: &mut usize) {
        if matches!(node.component, ui::Component::Input(_) | ui::Component::Select(_) | ui::Component::Slider(_) | ui::Component::Toggle(_)) {
            assert!(node.accessibility.label.is_some(), "{:?}", node.component);
            *controls += 1;
        }
        node.children.iter().for_each(|child| check(child, controls));
    }
    for locale in [Locale::En, Locale::De] {
        let mut controls = 0;
        view_rows(&GltfSnapshot::default(), &GltfViewConfig::default(), locale, "gltf").unwrap().iter().for_each(|row| check(row, &mut controls));
        assert!(controls > 3, "{controls}");
    }
}

/// 🌳️ The outliner: search and folding, the scene and node tree, then the document's resources. Rows select in the shared domain; only the visible window of rows is built.
#[expect(clippy::too_many_arguments, reason = "the document, its view, and the window it is drawn in")]
pub fn outliner(snapshot: &GltfSnapshot, document_id: &str, config: &GltfViewConfig, selected: &[String], windows: &TreeWindows<'_>, locale: Locale, controller: &'static str, editable: bool) -> UiAssemblyResult<BuiltNode> {
    let folded = if config.query.trim().is_empty() { folded_of(config, document_id, snapshot.document.nodes.len()) } else { Vec::new() };
    let concealed = concealed_of(config, &snapshot.document, document_id);
    let mut rows = outline::node_rows(&snapshot.document, &[], &folded, locale);
    rows.iter_mut().for_each(|row| row.hidden = entity_index(&row.id, "node").is_some_and(|index| concealed.contains(&index)));
    let rows = outline::search(rows, &config.query);
    let resources = outline::search(outline::resource_rows(&snapshot.document, locale), &config.query);
    let row = |row: &outline::OutlineRow| {
        let indent = "\u{2003}".repeat(row.depth.min(24));
        let hidden = if row.hidden { format!(" · {}", text(locale, "hidden", "ausgeblendet")) } else { String::new() };
        let fold = if !row.children { "" } else if row.collapsed { "▸ " } else { "▾ " };
        let mut builder = ui::tree_item(label(&format!("{indent}{fold}{}", row.name))?).try_id(row.id.as_str()).map_err(|_| full())?;
        builder = builder.description(UiText::try_from_string(format!("{}{hidden}", outline::kind_label(row.kind, locale))).map_err(|_| full())?);
        if editable && entity_index(&row.id, "node").is_some() {
            let mut drag = semio_plugin::UiFixedMap::default();
            let text_value = |value: String| UiText::try_from_string(value).map_err(|_| full());
            drag.try_insert(text_value(ui::TREE_ROW_REORDER_MIME.into())?, text_value(format!("{{\"op\":\"drop\",\"id\":\"{}\"}}", row.id))?).map_err(|_| full())?;
            builder = builder.draggable(true).drag_data(drag);
        }
        builder.try_build().map_err(|_| full())
    };
    let mut tools = vec![filter_row("gltf-outliner.search", text(locale, "Search", "Suchen"), &config.query, controller, "gltfSearch")?];
    let isolate = if isolated_of(config, document_id, snapshot.document.nodes.len()).is_empty() { ("Isolate selection", "Auswahl isolieren") } else { ("Leave isolation", "Isolierung beenden") };
    for (action, en, de) in [("gltfExpandAll", "Expand all", "Alle ausklappen"), ("gltfCollapseAll", "Collapse all", "Alle einklappen"), ("gltfToggleHidden", "Hide or show selection", "Auswahl ein- oder ausblenden"), ("gltfToggleIsolate", isolate.0, isolate.1), ("gltfShowAll", "Show all", "Alle einblenden")] {
        tools.push(tree_item_with_action(format!("gltf-outliner.action:{action}"), label(text(locale, en, de))?, None, ActionFactory::new(controller).action(action, None)?)?);
    }
    let nodes_title = if rows.is_empty() && config.query.is_empty() { text(locale, "Empty: open a file or choose an example", "Leer: Datei öffnen oder Beispiel wählen") } else { text(locale, "Scenes", "Szenen") };
    let mut tree = PanelTreeBuilder::new("gltf-outliner")?
        .section("gltf-outliner.filter", None, true, semio_plugin::ui_node_list(tools.into_iter().map(Ok))?)?
        .section("gltf-outliner.view", Some(label(text(locale, "View", "Ansicht"))?), false, semio_plugin::ui_node_list(view_rows(snapshot, config, locale, controller)?.into_iter().map(Ok))?)?
        .window_section(windows, "gltf-outliner.nodes", Some(label(nodes_title)?), true, &rows, row)?
        .window_section(windows, "gltf-outliner.resources", Some(label(text(locale, "Resources", "Ressourcen"))?), false, &resources, row)?
        .selected(selected.iter().filter(|id| entity_index(id, "node").is_some()).cloned())?
        .interaction_domain(controller, DOMAIN)?;
    if editable {
        tree = tree.drop_action(ActionFactory::new(controller).action("gltfReparentNode", None)?.0);
    }
    tree.build()
}

/// 🎛️ A choice of a view option.
fn select_row(option: &str, caption: &str, chosen: &str, options: &[(&str, &str)], controller: &'static str) -> UiAssemblyResult<BuiltNode> {
    let value = |text: &str| UiText::try_from_str(text).ok_or_else(full);
    let (action, args) = ActionFactory::new(controller).action("gltfSetViewOption", Some(map_of(&[("option", option)])?))?;
    let mut select = ui::select(value(chosen)?).try_id(format!("gltf-view.{option}.input")).map_err(|_| full())?;
    for (choice, name) in options {
        select = select.try_item(value(choice)?, label(name)?).map_err(|_| full())?;
    }
    let select = match args {
        Some(args) => select.try_on_with(Trigger::Change, action, args),
        None => select.try_on(Trigger::Change, action),
    }
    .map_err(|_| full())?;
    control_row(&format!("gltf-view.{option}"), caption, select.try_build().map_err(|_| full())?)
}

fn map_of(entries: &[(&str, &str)]) -> UiAssemblyResult<semio_plugin::UiValue> {
    let mut map = semio_plugin::UiMapBuilder::try_new().ok_or_else(full)?;
    for (key, value) in entries {
        map.push((*key).to_string(), semio_plugin::UiValue::Text(UiText::try_from_str(value).ok_or_else(full)?)).map_err(|_| full())?;
    }
    Ok(semio_plugin::UiValue::Map(map.finish()))
}

fn control_row(id: &str, caption: &str, mut child: BuiltNode) -> UiAssemblyResult<BuiltNode> {
    let caption = label(caption)?;
    child.accessibility.label = Some(caption.clone());
    ui::tree_item(caption).try_id(id).map_err(|_| full())?.try_child(child).map_err(|_| full())?.try_build().map_err(|_| full())
}

/// 👗️ The material variants a select can offer: the first thirty with short names, and the chosen one.
fn variant_options<'a>(variants: &'a [String], chosen: &str, locale: Locale) -> Vec<(&'a str, &'a str)> {
    let mut options = vec![("", text(locale, "Own materials", "Eigene Materialien"))];
    let short = |name: &&String| name.len() <= 200;
    options.extend(variants.iter().filter(short).take(30).chain(variants.iter().filter(short).skip(30).filter(|name| name.as_str() == chosen)).map(|name| (name.as_str(), name.as_str())));
    options
}

/// 👓️ The view controls: shading, lighting, tone mapping, projection, variant, exposure, grid, framing and view presets.
fn view_rows(snapshot: &GltfSnapshot, config: &GltfViewConfig, locale: Locale, controller: &'static str) -> UiAssemblyResult<Vec<BuiltNode>> {
    let mut rows = Vec::new();
    for (option, en, de, chosen, default) in [("shading", "Shading", "Darstellung", &config.shading, "material"), ("lighting", "Lighting", "Beleuchtung", &config.lighting, "studio"), ("toneMapping", "Tone mapping", "Tonwertkurve", &config.tone_mapping, "neutral"), ("projection", "Projection", "Projektion", &config.projection, "perspective")] {
        let options: Vec<(&str, &str)> = VIEW_CHOICES.iter().filter(|row| row.0 == option).map(|(_, value, en, de)| (*value, text(locale, en, de))).collect();
        rows.push(select_row(option, text(locale, en, de), if chosen.is_empty() { default } else { chosen }, &options, controller)?);
    }
    let variants = super::view::variant_names(&snapshot.document);
    if !variants.is_empty() {
        rows.push(select_row("variant", text(locale, "Material variant", "Materialvariante"), clipped(&config.variant, 200), &variant_options(&variants, &config.variant, locale), controller)?);
    }
    let (action, args) = ActionFactory::new(controller).action("gltfSetViewOption", Some(map_of(&[("option", "exposure")])?))?;
    let slider = ui::slider(if config.exposure > 0.0 { config.exposure } else { 1.0 }).min(0.1).max(4.0).step(0.05).precision(2).try_id("gltf-view.exposure.input").map_err(|_| full())?;
    let slider = match args {
        Some(args) => slider.try_on_with(Trigger::Change, action, args),
        None => slider.try_on(Trigger::Change, action),
    }
    .map_err(|_| full())?;
    rows.push(control_row("gltf-view.exposure", text(locale, "Exposure", "Belichtung"), slider.try_build().map_err(|_| full())?)?);
    let (action, args) = ActionFactory::new(controller).action("gltfSetViewOption", Some(map_of(&[("option", "grid")])?))?;
    let toggle = ui::toggle(!config.grid_off).try_id("gltf-view.grid.input").map_err(|_| full())?;
    let toggle = match args {
        Some(args) => toggle.try_on_with(Trigger::Change, action, args),
        None => toggle.try_on(Trigger::Change, action),
    }
    .map_err(|_| full())?;
    rows.push(control_row("gltf-view.grid", text(locale, "Grid", "Raster"), toggle.try_build().map_err(|_| full())?)?);
    rows.push(tree_item_with_action("gltf-view.frame", label(text(locale, "Frame selection", "Auswahl einrahmen"))?, None, ActionFactory::new(controller).action("gltfFrameSelection", None)?)?);
    for (preset, en, de) in PRESETS {
        let caption = format!("{}: {}", text(locale, "View from", "Ansicht von"), text(locale, en, de));
        rows.push(tree_item_with_action(format!("gltf-view.preset:{preset}"), label(&caption)?, None, ActionFactory::new(controller).action("gltfViewPreset", Some(map_of(&[("view", preset)])?))?)?);
    }
    Ok(rows)
}

/// 🩺️ Statistics of the document and every finding, most severe first.
pub fn findings(snapshot: &GltfSnapshot, revision: Option<cache::Revision>, windows: &TreeWindows<'_>, locale: Locale, controller: &'static str) -> UiAssemblyResult<BuiltNode> {
    let assembly = cache::assembly(snapshot, revision);
    let counts = assembly.statistics.clone();
    let statistics: Vec<(&str, u64)> = vec![
        (text(locale, "Nodes", "Knoten"), counts.nodes as u64),
        (text(locale, "Meshes", "Netze"), counts.meshes as u64),
        (text(locale, "Primitives", "Primitive"), counts.primitives as u64),
        (text(locale, "Triangles", "Dreiecke"), counts.triangles),
        (text(locale, "Vertices", "Eckpunkte"), counts.vertices),
        (text(locale, "Materials", "Materialien"), counts.materials as u64),
        (text(locale, "Textures", "Texturen"), counts.textures as u64),
        (text(locale, "Images", "Bilder"), counts.images as u64),
        (text(locale, "Animations", "Animationen"), counts.animations as u64),
        (text(locale, "Skins", "Skelette"), counts.skins as u64),
        (text(locale, "Data in bytes", "Daten in Byte"), counts.bytes),
    ];
    let mut found = assembly.findings.clone();
    found.sort_by_key(|finding| finding.severity);
    let found: Vec<(usize, _)> = found.into_iter().enumerate().collect();
    let title = if found.is_empty() { text(locale, "No findings", "Keine Befunde") } else { text(locale, "Findings", "Befunde") };
    PanelTreeBuilder::new("gltf-findings")?
        .window_section(windows, "gltf-findings.problems", Some(label(title)?), true, &found, |(index, finding)| {
            let severity = match finding.severity {
                GltfSeverity::Error => text(locale, "Error", "Fehler"),
                GltfSeverity::Warning => text(locale, "Warning", "Warnung"),
                GltfSeverity::Info => text(locale, "Note", "Hinweis"),
            };
            let message = finding.message.resolve(semio_ui_locale::Terminology::Native, locale);
            let (id, caption) = (format!("gltf-findings.problem:{index}"), label(&format!("{severity}: {message}"))?);
            let Some(target) = outline::pointed_entity(&snapshot.document, &finding.pointer) else { return tree_item_desc(id, caption, Some(finding.pointer.clone())) };
            let targets = format!("[{{\"granularity\":\"{GRANULARITY}\",\"id\":\"{target}\"}}]");
            let args = map_of(&[("domainId", DOMAIN), ("targets", &targets), ("merge", "replace"), ("method", "pick")])?;
            tree_item_with_action(id, caption, Some(finding.pointer.clone()), ActionFactory::new(controller).action(semio_plugin::INTERACTION_SELECT_ACTION_ID, Some(args))?)
        })?
        .window_section(windows, "gltf-findings.statistics", Some(label(text(locale, "Statistics", "Statistik"))?), true, &statistics, |(name, value)| tree_item_desc(format!("gltf-findings.statistic:{name}"), label(&format!("{name}: {value}"))?, None))?
        .build()
}
