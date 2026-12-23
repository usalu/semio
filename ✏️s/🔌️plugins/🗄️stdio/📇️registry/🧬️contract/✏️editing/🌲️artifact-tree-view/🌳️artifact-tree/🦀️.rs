//! 🌳️ The artifact tree kit: one windowed, read-only entity tree over an artifact's own structure, built from a small adapter (children of a node, label, icon) and bound to the artifact interaction domain.

use super::*;
use semio_s_artifact_stdio_contract_editing::{ARTIFACT_TREE_BODY_KEY, ARTIFACT_TREE_DOMAIN, ARTIFACT_TREE_GRANULARITY};

fn error(code: &'static str) -> PluginAssemblyError {
    PluginAssemblyError::new(code, "artifact tree UI admission failed")
}

fn text(value: &str) -> UiAssemblyResult<UiText> {
    UiText::try_from_str(value).ok_or_else(|| error("ui.artifact-tree.text"))
}

fn label(value: &str) -> UiAssemblyResult<ui::Label> {
    Ok(ui::Label(UiText::clipped(value)))
}

/// 📏️ Levels an artifact tree descends; a node this deep is a leaf, which keeps every row id inside the UI text capacity.
pub const ARTIFACT_TREE_MAX_DEPTH: usize = 24;
const ROOT_ID: &str = "artifact-tree";
const SECTION_ID: &str = "artifact-tree.rows";
const EMPTY_ID: &str = "artifact-tree.empty";
const LABEL_CLIP_CHARS: usize = 96;
const DESCRIPTION_CLIP_CHARS: usize = 64;
const IDENTIFYING_FIELDS: [&str; 6] = ["name", "id", "title", "label", "kind", "type"];
const IDENTIFYING_SCAN: usize = 12;
const XML_IDENTIFYING_ATTRIBUTES: [&str; 5] = ["name", "r", "id", "Id", "uri"];
const XML_ATTRIBUTE_SCAN: usize = 8;

/// 🧾️ One tree row: its label, an optional second line and the icon naming its kind of entity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArtifactTreeRow {
    pub label: String,
    pub description: Option<String>,
    pub icon: &'static str,
}

/// 🔌️ What an artifact says about its own structure. A node is addressed by the child indices leading to it from the root; the empty path is the root, whose children are the top-level rows.
pub trait ArtifactTreeAdapter {
    fn title(&self, locale: Locale) -> String;
    fn child_count(&self, path: &[usize]) -> usize;
    fn row(&self, path: &[usize], locale: Locale) -> Option<ArtifactTreeRow>;
    /// 🔽️ Whether the group at `path` opens on first paint.
    fn default_open(&self, _path: &[usize]) -> bool {
        false
    }
}

/// 🗣️ Picks the English or German text.
pub fn artifact_tree_say(locale: Locale, en: &'static str, de: &'static str) -> &'static str {
    if locale == Locale::De {
        de
    } else {
        en
    }
}

/// ✂️ Clips a label or a description to `limit` characters with an ellipsis, on a character boundary.
pub fn artifact_tree_clip(value: &str, limit: usize) -> String {
    let flat = value.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() <= limit {
        return flat;
    }
    let mut clipped: String = flat.chars().take(limit.saturating_sub(1)).collect();
    clipped.push('…');
    clipped
}

fn node_id(path: &[usize]) -> String {
    let mut id = String::from("artifact-tree.n");
    for index in path {
        id.push('.');
        id.push_str(&index.to_string());
    }
    id
}

fn row_node(adapter: &dyn ArtifactTreeAdapter, path: &[usize], locale: Locale, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let row = adapter.row(path, locale).ok_or_else(|| error("ui.artifact-tree.row"))?;
    let id = node_id(path);
    let mut item = ui_contract::tree_item(label(&artifact_tree_clip(&row.label, LABEL_CLIP_CHARS))?)
        .try_id(&id)
        .map_err(|_| error("ui.artifact-tree.row-id"))?
        .granularity(text(ARTIFACT_TREE_GRANULARITY)?)
        .icon(text(row.icon)?);
    if let Some(description) = row.description {
        item = item.description(UiText::clipped(&artifact_tree_clip(&description, DESCRIPTION_CLIP_CHARS)));
    }
    let count = if path.len() < ARTIFACT_TREE_MAX_DEPTH { adapter.child_count(path) } else { 0 };
    if count == 0 {
        return item.try_build().map_err(|_| error("ui.artifact-tree.leaf"));
    }
    tree_window_indexed_item(windows, item, &id, adapter.default_open(path), count, |index| {
        let mut child = path.to_vec();
        child.push(index);
        row_node(adapter, &child, locale, windows)
    })
}

/// 🎯️ The artifact tree as the framework walks it for pick targets: the same ids and depth the rows are built with.
struct AdapterTargets<'a> {
    adapter: &'a dyn ArtifactTreeAdapter,
    locale: Locale,
}

impl semio_plugin::tree_targets::TreeTargetSource for AdapterTargets<'_> {
    fn child_count(&self, path: &[usize]) -> usize {
        if path.len() < ARTIFACT_TREE_MAX_DEPTH { self.adapter.child_count(path) } else { 0 }
    }

    fn label(&self, path: &[usize]) -> Option<String> {
        self.adapter.row(path, self.locale).map(|row| artifact_tree_clip(&row.label, LABEL_CLIP_CHARS))
    }

    fn id(&self, path: &[usize]) -> String {
        node_id(path)
    }

    fn path(&self, id: &str) -> Option<Vec<usize>> {
        let path: Vec<usize> = id.strip_prefix("artifact-tree.n.")?.split('.').map(|index| index.parse().ok()).collect::<Option<_>>()?;
        (node_id(&path) == id).then_some(path)
    }
}

/// 📖️ What a pick-target read of the artifact tree answers, without any UI.
pub fn artifact_tree_targets(adapter: &dyn ArtifactTreeAdapter, locale: Locale, query: &semio_plugin::tree_targets::TreeTargetQuery) -> semio_plugin::tree_targets::TreeTargets {
    semio_plugin::tree_targets::read(&AdapterTargets { adapter, locale }, query)
}

/// 🌳️ Renders the artifact tree body: one windowed section of the top-level rows (nested groups stream through their own windows, every container stamps its full total) or the single empty-state hint, with the interaction domain bound to the tree.
pub fn render_artifact_tree(adapter: &dyn ArtifactTreeAdapter, view: &semio_plugin::ViewModel, controller_id: &'static str) -> UiAssemblyResult<BuiltNode> {
    let locale = view.locale;
    let windows = TreeWindows::for_body(view, ARTIFACT_TREE_BODY_KEY);
    let total = if semio_plugin::tree_targets::answer(ARTIFACT_TREE_DOMAIN, &AdapterTargets { adapter, locale }) { 0 } else { adapter.child_count(&[]) };
    let title = label(&artifact_tree_clip(&adapter.title(locale), LABEL_CLIP_CHARS))?;
    let builder = semio_plugin::PanelTreeBuilder::new(ROOT_ID)?;
    let builder = if total == 0 {
        let empty = semio_plugin::tree_item(EMPTY_ID, artifact_tree_say(locale, "Nothing in this artifact yet", "Noch nichts in diesem Artefakt"))?;
        builder.section(SECTION_ID, Some(title), true, semio_plugin::ui_node_list([Ok(empty)])?)?
    } else {
        builder.window_indexed_section(&windows, SECTION_ID, Some(title), true, total, |index| row_node(adapter, &[index], locale, &windows))?
    };
    builder.interaction_domain(controller_id, ARTIFACT_TREE_DOMAIN)?.build()
}

/// 📋️ The rows of the first `limit` top-level entries, without any UI: what language-agnostic fixtures compare against.
pub fn artifact_tree_top_rows(adapter: &dyn ArtifactTreeAdapter, locale: Locale, limit: usize) -> Vec<ArtifactTreeRow> {
    (0..adapter.child_count(&[]).min(limit)).filter_map(|index| adapter.row(&[index], locale)).collect()
}

/// 🧬️ The generic adapter: any `SnapshotDetailsProvider` — the schema-resolved view of the snapshot value, or an artifact's own provider — as a tree. XML element trees read as elements and their children; every other object and list as its fields and items.
pub struct ProviderArtifactTree<'a, P: SnapshotDetailsProvider + ?Sized> {
    provider: &'a P,
    title: &'static str,
    title_de: &'static str,
}

impl<'a, P: SnapshotDetailsProvider + ?Sized> ProviderArtifactTree<'a, P> {
    pub fn new(provider: &'a P) -> Self {
        Self { provider, title: "Document", title_de: "Dokument" }
    }

    /// 🏷️ Names the tree's root section in English and German.
    pub fn titled(mut self, title: &'static str, title_de: &'static str) -> Self {
        self.title = title;
        self.title_de = title_de;
        self
    }

    fn field(path: &[SnapshotDetailPathSegment], name: &str) -> Vec<SnapshotDetailPathSegment> {
        let mut at = path.to_vec();
        at.push(SnapshotDetailPathSegment::Key(name.into()));
        at
    }

    fn string_at(&self, path: &[SnapshotDetailPathSegment], field: &str) -> Option<String> {
        match self.provider.value(&Self::field(path, field))? {
            SnapshotDetailValue::String(value) => Some(value),
            _ => None,
        }
    }

    fn is_xml_element(&self, path: &[SnapshotDetailPathSegment]) -> bool {
        matches!(self.provider.value(path), Some(SnapshotDetailValue::Object))
            && self.string_at(path, "kind").is_some_and(|kind| kind == "element")
            && self.string_at(path, "name").is_some()
            && matches!(self.provider.value(&Self::field(path, "children")), Some(SnapshotDetailValue::Array))
    }

    fn attributes_path(&self, at: &[SnapshotDetailPathSegment]) -> Vec<SnapshotDetailPathSegment> {
        let attrs = Self::field(at, "attrs");
        if self.provider.value(&attrs).is_some() {
            attrs
        } else {
            Self::field(at, "attributes")
        }
    }

    fn is_xml_leaf(&self, path: &[SnapshotDetailPathSegment]) -> bool {
        matches!(self.provider.value(path), Some(SnapshotDetailValue::Object)) && self.string_at(path, "kind").is_some_and(|kind| matches!(kind.to_ascii_lowercase().as_str(), "text" | "cdata" | "comment")) && self.string_at(path, "text").is_some()
    }

    fn step(&self, at: &[SnapshotDetailPathSegment], index: usize) -> Option<(Vec<SnapshotDetailPathSegment>, bool)> {
        if self.is_xml_element(at) {
            let mut child = Self::field(at, "children");
            child.push(SnapshotDetailPathSegment::Index(index));
            return Some((child, true));
        }
        let mut child = at.to_vec();
        match self.provider.value(at)? {
            SnapshotDetailValue::Object => child.push(SnapshotDetailPathSegment::Key(self.provider.object_key(at, index)?)),
            SnapshotDetailValue::Array => child.push(SnapshotDetailPathSegment::Index(index)),
            _ => return None,
        }
        Some((child, false))
    }

    pub(crate) fn resolve(&self, path: &[usize]) -> Option<(Vec<SnapshotDetailPathSegment>, bool)> {
        let mut at = Vec::new();
        let mut via_children = false;
        for &index in path {
            (at, via_children) = self.step(&at, index)?;
        }
        Some((at, via_children))
    }

    pub(crate) fn scalar_text(value: &SnapshotDetailValue, locale: Locale) -> String {
        match value {
            SnapshotDetailValue::Null => "null".into(),
            SnapshotDetailValue::Bool(value) => value.to_string(),
            SnapshotDetailValue::Number(Number::UInt(value)) => value.to_string(),
            SnapshotDetailValue::Number(Number::Int(value)) => value.to_string(),
            SnapshotDetailValue::Number(Number::Float(value)) => value.to_string(),
            SnapshotDetailValue::String(value) => format!("\"{}\"", artifact_tree_clip(value, DESCRIPTION_CLIP_CHARS)),
            SnapshotDetailValue::Bytes { len } => format!("{len} {}", artifact_tree_say(locale, "bytes", "Bytes")),
            SnapshotDetailValue::Array | SnapshotDetailValue::Object => String::new(),
        }
    }

    fn icon(value: &SnapshotDetailValue) -> &'static str {
        match value {
            SnapshotDetailValue::Object => "folder",
            SnapshotDetailValue::Array => "list",
            SnapshotDetailValue::String(_) => "type",
            SnapshotDetailValue::Number(_) => "hash",
            SnapshotDetailValue::Bool(_) => "toggle-left",
            SnapshotDetailValue::Bytes { .. } => "file",
            SnapshotDetailValue::Null => "circle",
        }
    }

    fn identifying(&self, at: &[SnapshotDetailPathSegment]) -> Option<String> {
        (0..self.provider.child_count(at).min(IDENTIFYING_SCAN)).find_map(|index| {
            let key = self.provider.object_key(at, index)?;
            if !IDENTIFYING_FIELDS.contains(&key.as_str()) {
                return None;
            }
            self.string_at(at, &key).filter(|value| !value.is_empty())
        })
    }

    fn xml_label(&self, at: &[SnapshotDetailPathSegment]) -> String {
        let name = self.string_at(at, "name").unwrap_or_default();
        let attrs = self.attributes_path(at);
        let count = if matches!(self.provider.value(&attrs), Some(SnapshotDetailValue::Array)) { self.provider.child_count(&attrs) } else { 0 };
        for index in 0..count.min(XML_ATTRIBUTE_SCAN) {
            let mut attribute = attrs.clone();
            attribute.push(SnapshotDetailPathSegment::Index(index));
            if let (Some(key), Some(value)) = (self.string_at(&attribute, "name"), self.string_at(&attribute, "value")) {
                if XML_IDENTIFYING_ATTRIBUTES.contains(&key.as_str()) {
                    return format!("{name} [{key}={value}]");
                }
            }
        }
        name
    }

    fn collection_size(count: usize, object: bool, locale: Locale) -> String {
        match (object, count == 1) {
            (true, true) => format!("1 {}", artifact_tree_say(locale, "field", "Feld")),
            (true, false) => format!("{count} {}", artifact_tree_say(locale, "fields", "Felder")),
            (false, true) => format!("1 {}", artifact_tree_say(locale, "item", "Eintrag")),
            (false, false) => format!("{count} {}", artifact_tree_say(locale, "items", "Einträge")),
        }
    }
}

impl<P: SnapshotDetailsProvider + ?Sized> ArtifactTreeAdapter for ProviderArtifactTree<'_, P> {
    fn title(&self, locale: Locale) -> String {
        artifact_tree_say(locale, self.title, self.title_de).to_string()
    }

    fn child_count(&self, path: &[usize]) -> usize {
        let Some((at, _)) = self.resolve(path) else { return 0 };
        if self.is_xml_element(&at) {
            return self.provider.child_count(&Self::field(&at, "children"));
        }
        match self.provider.value(&at) {
            Some(SnapshotDetailValue::Object | SnapshotDetailValue::Array) => self.provider.child_count(&at),
            Some(_) if path.is_empty() => 1,
            _ => 0,
        }
    }

    fn row(&self, path: &[usize], locale: Locale) -> Option<ArtifactTreeRow> {
        let root = self.provider.value(&[])?;
        if !matches!(root, SnapshotDetailValue::Object | SnapshotDetailValue::Array) {
            return Some(ArtifactTreeRow { label: self.title(locale), description: Some(Self::scalar_text(&root, locale)), icon: Self::icon(&root) });
        }
        let (at, via_children) = self.resolve(path)?;
        let value = self.provider.value(&at)?;
        if via_children && self.is_xml_element(&at) {
            let attributes = self.provider.child_count(&self.attributes_path(&at));
            let children = self.provider.child_count(&Self::field(&at, "children"));
            let description = (attributes > 0).then(|| format!("{attributes} {}", artifact_tree_say(locale, "attributes", "Attribute"))).or_else(|| (children > 0).then(|| Self::collection_size(children, false, locale)));
            return Some(ArtifactTreeRow { label: self.xml_label(&at), description, icon: "file-code" });
        }
        if via_children && self.is_xml_leaf(&at) {
            return Some(ArtifactTreeRow { label: self.string_at(&at, "kind")?, description: self.string_at(&at, "text"), icon: "file-text" });
        }
        let presentation = self.provider.presentation(&at, locale);
        let (key, ordinal) = match at.last()? {
            SnapshotDetailPathSegment::Key(key) => (Some(key.clone()), None),
            SnapshotDetailPathSegment::Index(index) => (None, Some(index + 1)),
        };
        let mut label = presentation.as_ref().map(|presentation| presentation.label.clone()).or(key).unwrap_or_else(|| format!("{} {}", artifact_tree_say(locale, "Item", "Eintrag"), ordinal.unwrap_or(1)));
        let mut description = presentation.and_then(|presentation| presentation.description);
        let xml = self.is_xml_element(&at);
        match &value {
            SnapshotDetailValue::Object | SnapshotDetailValue::Array => {
                let is_object = matches!(value, SnapshotDetailValue::Object);
                if xml {
                    description = description.or_else(|| Some(format!("<{}>", self.string_at(&at, "name").unwrap_or_default())));
                } else {
                    if let (true, Some(identity)) = (is_object && ordinal.is_some(), self.identifying(&at)) {
                        label = format!("{label} · {identity}");
                    }
                    description = description.or_else(|| Some(Self::collection_size(self.provider.child_count(&at), is_object, locale)));
                }
            }
            scalar => description = Some(Self::scalar_text(scalar, locale)),
        }
        Some(ArtifactTreeRow { label, description, icon: if xml { "file-code" } else { Self::icon(&value) } })
    }

    fn default_open(&self, path: &[usize]) -> bool {
        path.len() == 1 && self.child_count(path) <= 8
    }
}

/// 🌳️ The artifact tree of a snapshot: the artifact's own spec when its kind has one, else the generic adapter over the schema-resolved value.
pub fn render_artifact_tree_snapshot<S: ArtifactDsl + ToValue>(doc: &semio_plugin::ArtifactView<'_, S>, view: &semio_plugin::ViewModel, controller_id: &'static str) -> UiAssemblyResult<BuiltNode> {
    let provider = DslSnapshotDetailsProvider::new_with_schema_hint(doc.snapshot, Some(controller_id));
    match artifact_tree_spec_for(controller_id) {
        Some(spec) => render_artifact_tree(&SpecArtifactTree::new(&provider, spec), view, controller_id),
        None => render_artifact_tree(&ProviderArtifactTree::new(&provider), view, controller_id),
    }
}

/// 🌳️ The artifact tree of an artifact's own details provider through the generic adapter.
pub fn render_artifact_tree_provider<P: SnapshotDetailsProvider + ?Sized>(provider: &P, view: &semio_plugin::ViewModel, controller_id: &'static str) -> UiAssemblyResult<BuiltNode> {
    render_artifact_tree(&ProviderArtifactTree::new(provider), view, controller_id)
}

/// 🧪️ Checks one editor's own half of the artifact tree contract and hands back its rendered body for the framework law: the manifest declares the Workbench artifact tab with the tree body and the tree's interaction domain, the editor's `render` answers that body for the given fixture document, and the body has at least one row. The tree shape, descendants, activation verbs and entity arguments are the framework's `assert_artifact_panel_tree`, which the caller applies to the returned body (stdio cannot call it from here: the law lives behind the `artifact-app-testing` feature of the plugin SDK, which only an editor's dev-dependencies enable). The caller holds the UI value arena for the duration.
pub fn check_artifact_tree_contract<E: semio_plugin::ArtifactEditor>(definition: &semio_plugin::AppDefinition, snapshot: &E::Snapshot) -> Result<semio_plugin::ComponentTree, String> {
    let tab = definition.panel_tabs.iter().find(|tab| tab.kind == semio_plugin::PanelTabKind::App(semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_ID.into())).ok_or("the manifest declares no artifact tab")?;
    if tab.group != semio_plugin::PanelGroup::Workbench || tab.body_key.as_deref() != Some(ARTIFACT_TREE_BODY_KEY) || !tab.children.is_empty() {
        return Err("the artifact tab is not the Workbench tab of the artifact tree body".into());
    }
    if !definition.interactions.iter().any(|interaction| interaction.id == ARTIFACT_TREE_DOMAIN) {
        return Err("the manifest declares no artifact tree interaction domain".into());
    }
    let slot = semio_plugin::PanelSlot::Tool(semio_s_artifact_stdio_contract_editing::ARTIFACT_TREE_TOOL_ID.into());
    if definition.scopes.panel_slots.iter().filter(|entry| entry.panel_tab_id == tab.id()).map(|entry| &entry.slot).collect::<Vec<_>>() != [&slot] {
        return Err("the artifact tab is not the one panel of the artifact tree Tool".into());
    }
    let owner = semio_plugin::InteractionOwner::Tool(semio_s_artifact_stdio_contract_editing::ARTIFACT_TREE_TOOL_ID.into());
    if definition.scopes.interaction_owners.iter().filter(|entry| entry.interaction_id == ARTIFACT_TREE_DOMAIN).map(|entry| &entry.owner).collect::<Vec<_>>() != [&owner] {
        return Err("the artifact tree interaction domain is not owned by exactly the artifact tree Tool".into());
    }
    let config = E::Config::default();
    let history = semio_plugin::HistoryView::empty();
    let document = semio_plugin::ArtifactView::new(snapshot, &history);
    let configuration = semio_plugin::ConfigView { snapshot: &config, window: None };
    let view = semio_plugin::ViewModel::new(Locale::En, semio_ui_locale::Terminology::Native);
    let tree = E::render(ARTIFACT_TREE_BODY_KEY, &document, &configuration, &view).map_err(|error| format!("render refused the artifact tree: {error:?}"))?;
    let populated = tree.root.children.iter().next().is_some_and(|section| section.children.iter().next().is_some());
    if populated { Ok(tree) } else { Err("the artifact tree body is empty".into()) }
}
