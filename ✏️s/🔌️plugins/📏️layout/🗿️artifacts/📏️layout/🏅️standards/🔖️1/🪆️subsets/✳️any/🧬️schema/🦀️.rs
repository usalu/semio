//! 🧬️ Layout artifact schema — every field of the artifact with its state class.

#![allow(clippy::result_large_err)]
#![allow(unexpected_cfgs)]
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as schema;


use protocol::{Identified, Patchable};
use semio_plugin::{ArtifactKindSpec, MediaClass, MediaForm, MediaType, OsMediaCapability};
use crate::snapshot::LayoutSnapshot;
use semio_framework_artifact_reference::{Dialect, StandardId};
use semio_framework_value::DslValue as Value;
use semio_framework_value::FromValue;
use semio_framework_value::ToValue;
use semio_framework_io_ports::{EmbeddedChildSlotV1, VectorScene};
use protocol::{MutationKind, SemanticDescriptor};
use schema::ArtifactSchema;
use semio_framework_artifact_reference::schema::SubsetId;
//#region 🔖️Artifact
/// 🧬️ layout document artifact state.
#[derive(Clone, Debug, PartialEq, ArtifactSchema, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[artifact_schema(id = "s.layout.layout")]
pub struct LayoutArtifact {
    #[state(artifact)]
    pub schema: String,
    #[state(artifact)]
    pub name: String,
    #[state(artifact)]
    pub grid: GridSettings,
    #[state(artifact)]
    pub paragraph_styles: Vec<ParagraphStyle>,
    #[state(artifact)]
    pub character_styles: Vec<CharacterStyle>,
    #[state(artifact)]
    pub stories: Vec<TextStory>,
    #[state(artifact)]
    pub links: Vec<ImageLink>,
    #[state(artifact)]
    pub parent_pages: Vec<ParentPage>,
    #[state(artifact)]
    pub spreads: Vec<Spread>,
    #[state(artifact)]
    #[child(kind = "s.draw.drawing")]
    pub pages: Vec<Page>,
    #[state(artifact)]
    pub print_target: Option<String>,
    #[state(artifact)]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub data_fields: Option<semio_framework_value_dictionary::QuestionDictionary>,
    #[state(artifact)]
    #[child(kind = "s.draw.drawing")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub background_drawing: Option<LayoutDrawingMember>,
    #[state(artifact)]
    #[link_slot(roles("model"))]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub referenced_model: Option<store::ArtifactLink>,
}
//#endregion 🔖️Artifact

//#region 🔖️Conversions
impl Default for LayoutArtifact {
    fn default() -> Self {
        Self {
            schema: LAYOUT_DOCUMENT_SCHEMA.into(),
            name: String::new(),
            grid: GridSettings { baseline_grid: 12.0, baseline_offset: 0.0, snap_to_baseline: false },
            paragraph_styles: Vec::new(),
            character_styles: Vec::new(),
            stories: Vec::new(),
            links: Vec::new(),
            parent_pages: Vec::new(),
            spreads: Vec::new(),
            pages: Vec::new(),
            print_target: None,
            data_fields: None,
            background_drawing: None,
            referenced_model: None,
        }
    }
}

impl LayoutArtifact {
    /// 📸️ Persisted subset.
    pub fn to_snapshot(&self) -> crate::snapshot::LayoutSnapshot {
        crate::snapshot::LayoutSnapshot {
            schema: self.schema.clone(),
            name: self.name.clone(),
            grid: self.grid.clone(),
            paragraph_styles: self.paragraph_styles.clone(),
            character_styles: self.character_styles.clone(),
            stories: self.stories.clone(),
            links: self.links.clone(),
            parent_pages: self.parent_pages.clone(),
            spreads: self.spreads.clone(),
            pages: self.pages.clone(),
            print_target: self.print_target.clone(),
            data_fields: self.data_fields.clone(),
            background_drawing: self.background_drawing.clone(),
            referenced_model: self.referenced_model.clone(),
        }
    }

    /// 🧬️ Builds the document artifact from its snapshot.
    pub fn from_snapshot(snapshot: crate::snapshot::LayoutSnapshot) -> Self {
        Self {
            schema: snapshot.schema,
            name: snapshot.name,
            grid: snapshot.grid,
            paragraph_styles: snapshot.paragraph_styles,
            character_styles: snapshot.character_styles,
            stories: snapshot.stories,
            links: snapshot.links,
            parent_pages: snapshot.parent_pages,
            spreads: snapshot.spreads,
            pages: snapshot.pages,
            print_target: snapshot.print_target,
            data_fields: snapshot.data_fields,
            background_drawing: snapshot.background_drawing,
            referenced_model: snapshot.referenced_model,

        }
    }

    /// 🔄 Writes persistent fields from a snapshot into this artifact.
    pub fn set_snapshot(&mut self, snapshot: crate::snapshot::LayoutSnapshot) {
        self.schema = snapshot.schema;
        self.name = snapshot.name;
        self.grid = snapshot.grid;
        self.paragraph_styles = snapshot.paragraph_styles;
        self.character_styles = snapshot.character_styles;
        self.stories = snapshot.stories;
        self.links = snapshot.links;
        self.parent_pages = snapshot.parent_pages;
        self.spreads = snapshot.spreads;
        self.pages = snapshot.pages;
        self.print_target = snapshot.print_target;
        self.data_fields = snapshot.data_fields;
        self.background_drawing = snapshot.background_drawing;
        self.referenced_model = snapshot.referenced_model;
    }
}
//#endregion 🔖️Conversions

//#endregion 🔖️Descriptor
//#region 🏗️DerivedConstruction

//#endregion 🏗️DerivedConstruction

//#region 🧐️DerivedAnalysis

//#endregion 🧐️DerivedAnalysis

//#region 📄️Document


pub struct ResolvedFrame {
    pub parent: bool,
    pub frame_index: usize,
    pub frame: crate::Frame,
    pub inherited: bool,
}


pub struct ResolvedFrameRef<'a> {
    pub parent: bool,
    pub frame_index: usize,
    /// 🧱 Original frame data before page or gesture overrides.
    pub frame: &'a Frame,
    pub inherited: bool,
    page_override: Option<&'a PageOverride>,
    planned: Option<&'a LayoutBounds>,
}

impl ResolvedFrameRef<'_> {
    /// 📐 Effective bounds used for both viewport culling and drawing.
    pub fn bounds(&self) -> &LayoutBounds {
        self.planned.or_else(|| self.page_override.and_then(|row| row.bounds.as_ref())).unwrap_or_else(|| self.frame.bounds())
    }

    /// 👁️ Effective visibility of the original frame on this page.
    pub fn visible(&self) -> bool {
        self.page_override.and_then(|row| row.visible).unwrap_or_else(|| self.frame.visible())
    }

    /// 🔒 Effective lock state of the original frame on this page.
    pub fn locked(&self) -> bool {
        self.page_override.and_then(|row| row.locked).unwrap_or_else(|| self.frame.locked())
    }

    fn into_owned(self) -> ResolvedFrame {
        let mut frame = self.frame.clone();
        if let Some(row) = self.page_override {
            apply_page_override(&mut frame, row);
        }
        if let Some(bounds) = self.planned {
            match &mut frame {
                Frame::Rect { bounds: target, .. } | Frame::Text { bounds: target, .. } | Frame::Image { bounds: target, .. } | Frame::Card { bounds: target, .. } => *target = bounds.clone(),
            }
        }
        ResolvedFrame { parent: self.parent, frame_index: self.frame_index, frame, inherited: self.inherited }
    }
}

impl ResolvedFrame {
    /// 🔖 Borrows a frame whose page overrides have already been applied.
    pub fn as_resolved_ref(&self) -> ResolvedFrameRef<'_> {
        ResolvedFrameRef { parent: self.parent, frame_index: self.frame_index, frame: &self.frame, inherited: self.inherited, page_override: None, planned: None }
    }
}

pub fn apply_page_override(frame: &mut crate::Frame, page_override: &crate::PageOverride) {
    if let Some(bounds) = &page_override.bounds {
        match frame {
            crate::Frame::Rect { bounds: target, .. } | crate::Frame::Text { bounds: target, .. } | crate::Frame::Image { bounds: target, .. } | crate::Frame::Card { bounds: target, .. } => *target = bounds.clone(),
        }
    }
    match frame {
        crate::Frame::Rect { visible, locked, .. } | crate::Frame::Text { visible, locked, .. } | crate::Frame::Image { visible, locked, .. } | crate::Frame::Card { visible, locked, .. } => {
            if page_override.visible.is_some() {
                *visible = page_override.visible;
            }
            if page_override.locked.is_some() {
                *locked = page_override.locked;
            }
        }
    }
}

/// 👁️ Changed bounds of selected live frames during one uncommitted gesture.
#[derive(semio_framework_value::RetireOwned)]
pub struct FrameBoundsPreview {
    source: usize,
    page: usize,
    rows: Vec<(usize, LayoutBounds)>,
}

impl FrameBoundsPreview {
    /// 📐️ Applies one transform to unlocked local targets and validates every result before publishing any.
    pub fn for_transform(
        doc: &crate::snapshot::LayoutSnapshot,
        page_id: &str,
        targets: &[String],
        transform: impl Fn(&LayoutBounds) -> LayoutBounds,
    ) -> Option<Self> {
        let mut pending: std::collections::HashSet<_> = targets.iter().map(String::as_str).collect();
        if pending.is_empty() || pending.len() != targets.len() { return None; }
        let (page_index, page) = doc.pages.iter().enumerate().find(|(_, page)| page.id == page_id)?;
        let mut rows = Vec::new();
        for (index, frame) in page.frames.iter().enumerate() {
            if !pending.remove(frame.id()) { continue; }
            if !frame_edits_blocked(doc, page, frame) {
                let next = transform(frame.bounds());
                validation::validate_frame_bounds(&next).ok()?;
                if next != *frame.bounds() { rows.push((index, next)); }
            }
            if pending.is_empty() { break; }
        }
        (!rows.is_empty()).then_some(Self { source: doc as *const _ as usize, page: page_index, rows })
    }

    /// 🧭️ Resolves only addresses from the original snapshot and local page.
    pub fn bounds(&self, doc: &crate::snapshot::LayoutSnapshot, page: usize, frame: usize) -> Option<&LayoutBounds> {
        if self.source != doc as *const _ as usize || self.page != page { return None; }
        self.bounds_at(frame)
    }

    fn bounds_at(&self, frame: usize) -> Option<&LayoutBounds> {
        self.rows.binary_search_by_key(&frame, |(index, _)| *index).ok().map(|index| &self.rows[index].1)
    }

    fn matches_page(&self, doc: &crate::snapshot::LayoutSnapshot, page: &Page) -> bool {
        self.source == doc as *const _ as usize && doc.pages.get(self.page).is_some_and(|original| std::ptr::eq(original, page))
    }
}

/// 🗂️ Resolves accepted frames in stable layer order, retaining their original indices.
pub fn resolve_page_where(doc: &crate::snapshot::LayoutSnapshot, page: &Page, include: impl Fn(&str, &LayoutBounds) -> bool) -> Vec<ResolvedFrame> {
    resolve_page_with_preview(doc, page, None, include)
}

/// 🎨️ Projects provisional local bounds before culling and copying accepted frames.
pub fn resolve_page_with_preview(doc: &crate::snapshot::LayoutSnapshot, page: &Page, preview: Option<&FrameBoundsPreview>, include: impl Fn(&str, &LayoutBounds) -> bool) -> Vec<ResolvedFrame> {
    resolve_page_sources(doc, page, preview, include).into_iter().map(ResolvedFrameRef::into_owned).collect()
}

/// 🧭 Borrows the accepted original frames in stable layer order with their effective page overrides.
pub fn resolve_page_sources<'a>(doc: &'a crate::snapshot::LayoutSnapshot, page: &'a Page, preview: Option<&'a FrameBoundsPreview>, include: impl Fn(&str, &LayoutBounds) -> bool) -> Vec<ResolvedFrameRef<'a>> {
    let preview = preview.filter(|preview| preview.matches_page(doc, page));
    let mut result = Vec::new();
    let mut append = |frames: &'a [Frame], layers: &[Layer], overrides: &'a [PageOverride], parent: bool| {
        let ranks: std::collections::HashMap<_, _> = layers.iter().enumerate().map(|(index, layer)| (layer.id.as_str(), index)).collect();
        let overrides: std::collections::HashMap<_, _> = overrides.iter().rev().map(|row| (row.object_id.as_str(), row)).collect();
        let first = result.len();
        result.extend(frames.iter().enumerate().filter_map(|(frame_index, frame)| {
            let page_override = overrides.get(frame.id()).copied();
            let planned = if parent { None } else { preview.and_then(|preview| preview.bounds_at(frame_index)) };
            let source = ResolvedFrameRef { parent, frame_index, frame, inherited: parent && page_override.is_none(), page_override, planned };
            include(frame.id(), source.bounds()).then_some(source)
        }));
        result[first..].sort_by_key(|source| ranks.get(source.frame.layer_id()).copied().unwrap_or(layers.len()));
    };
    if let Some(parent) = page.parent_page_id.as_ref().and_then(|id| doc.parent_pages.iter().find(|parent| &parent.id == id)) {
        append(&parent.frames, &parent.layers, &page.overrides, true);
    }
    append(&page.frames, &page.layers, &[], false);
    result
}

/// 📄️ Resolves every parent and local frame for document-wide projections.
pub fn resolve_page(doc: &crate::snapshot::LayoutSnapshot, page: &Page) -> Vec<ResolvedFrame> {
    resolve_page_where(doc, page, |_, _| true)
}
//#endregion 📄️Document

//#region 🔖️DocumentHelpers


/// 🎨️ Formats an optional RGBA color as a comma-separated text field value; two consumers
/// (`📌️panels/🔍️inspection` reads it, `🎮️commands/🖼️add-frame` parses it back via `text_to_rgba`).
pub fn rgba_to_text(color: &Option<[f32; 4]>) -> String {
    color.map(|channels| channels.iter().map(|channel| channel.to_string()).collect::<Vec<_>>().join(", ")).unwrap_or_default()
}

fn color_channel(value: f32) -> u8 {
    (value.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// 🎨️ `#rrggbb` for a color input. An absent color is black so the picker still has a value.
pub fn rgba_to_hex(color: &Option<[f32; 4]>) -> String {
    let [red, green, blue, _] = color.unwrap_or([0.0, 0.0, 0.0, 1.0]);
    format!("#{:02x}{:02x}{:02x}", color_channel(red), color_channel(green), color_channel(blue))
}

fn hex_byte(text: &str) -> Option<u8> {
    u8::from_str_radix(text, 16).ok()
}

/// 🎨️ Parses `r, g, b, a` or `#rgb` / `#rrggbb` / `#rrggbbaa` into an RGBA color.
pub fn text_to_rgba(text: &str) -> Option<[f32; 4]> {
    let text = text.trim();
    if let Some(hex) = text.strip_prefix('#') {
        let (red, green, blue, alpha) = match hex.len() {
            3 => {
                let chars: Vec<char> = hex.chars().collect();
                (hex_byte(&format!("{}{}", chars[0], chars[0]))?, hex_byte(&format!("{}{}", chars[1], chars[1]))?, hex_byte(&format!("{}{}", chars[2], chars[2]))?, 255)
            }
            6 => (hex_byte(&hex[0..2])?, hex_byte(&hex[2..4])?, hex_byte(&hex[4..6])?, 255),
            8 => (hex_byte(&hex[0..2])?, hex_byte(&hex[2..4])?, hex_byte(&hex[4..6])?, hex_byte(&hex[6..8])?),
            _ => return None,
        };
        return Some([red as f32 / 255.0, green as f32 / 255.0, blue as f32 / 255.0, alpha as f32 / 255.0]);
    }
    let parts: Vec<f32> = text.split(',').filter_map(|part| part.trim().parse::<f32>().ok()).collect();
    (parts.len() == 4).then(|| [parts[0], parts[1], parts[2], parts[3]])
}
//#endregion 🔖️DocumentHelpers

//#region 🧪️DocumentTests

//#endregion 🧪️DocumentTests

//#region 🧬️DerivedArtifactFacets

//#endregion 🧬️DerivedArtifactFacets

//#region 🔁️Re-exports

/// 🔁️ Entities this module's schema exports and its crate declares elsewhere.


//#endregion 🔁️Re-exports

pub const LAYOUT_DOCUMENT_SCHEMA: &str = "layout.layout";

/// 🪪️ This artifact's compile-time surface coordinate (ticket
/// 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §1) — lives at the ARTIFACT level (not
/// under `✏️editor`/`👁️viewer`) specifically so a viewer file can read it without ever importing
/// through the sibling editor module. `artifact_kind = "s.layout.layout"` matches
/// `🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️component.rs`'s own `#[artifact_schema(id =
/// "s.layout.layout")]`; `standard`/`subset` match this file's own
/// `🏅️standards/🔖️1/🪆️subsets/✳️any` location — the canonical surface id is `s.layout.layout@1/*#editor`
/// / `s.layout.layout@1/*#viewer`, exactly the contract §1 grammar. This SDK compile-time
/// `Dialect` identifies Layout; genuine Drawing member handles independently retain their
/// wire `semio_framework_artifact_reference::ArtifactDialect` coordinates.
pub const LAYOUT_DIALECT: Dialect = Dialect { artifact_kind: "s.layout.layout", standard: StandardId("1"), subset: SubsetId::ANY };

/// 📄️ A page visits genuine Drawing references through its containing pages member slot.
impl semio_framework_schema_composition::ChildFieldRefs for Page {
    const MANY: bool = true;
    fn visit_child_field<'a, V: semio_framework_schema_composition::ChildRefVisitor<'a>>(
        &'a self,
        slot: &'static str,
        visitor: &mut V,
    ) -> Result<(), V::Error> {
        visitor.step()?;
        semio_framework_schema_composition::ChildFieldRefs::visit_child_field(&self.background_drawing, slot, visitor)
    }
}
/// 🪪️ A document or physical page selects one independently owned Drawing member.
#[derive(Clone,Copy,Debug,PartialEq,Eq,semio_framework_value::RetireOwned)]
pub enum DrawingSourceAddress{Document,Page(usize)}
/// 🧸️ A compile-time marker for a genuine Draw member reference.
pub struct LayoutBackgroundDrawing;

/// 👻️ Ephemeral catalogue drag-ghost state (layout app config / artifact local-ui).
#[derive(Clone, Debug, Default, PartialEq, semio_framework_dsl_record_derive::DslRecord, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase", default))]
#[value(rename_all = "camelCase", default)]
pub struct LayoutDropPreviewState {
    pub kind: String,
    pub x: f64,
    pub y: f64,
}

/// 📷️ Per-window camera pose shared by the exact Blueprint and Preview config owner records.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::NativeReceive, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct LayoutCamera {
    pub x: f64,
    pub y: f64,
    pub zoom: f64,
}

impl Default for LayoutCamera {
    fn default() -> Self {
        Self { x: 0.0, y: 0.0, zoom: 1.0 }
    }
}

#[derive(Clone, Debug, semio_framework_dsl_record_derive::DslRecord, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(deny_unknown_fields)]
pub struct LayoutRect {
    pub x: f64,
    pub y: f64,
    #[cfg_attr(any(test, feature = "testkit"), serde(rename = "w"))]
    #[value(rename = "w")]
    pub width: f64,
    #[cfg_attr(any(test, feature = "testkit"), serde(rename = "h"))]
    #[value(rename = "h")]
    pub height: f64,
}

#[derive(Clone, Debug, semio_framework_dsl_record_derive::DslRecord, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(deny_unknown_fields)]
pub struct LayoutBounds {
    pub x: f64,
    pub y: f64,
    #[cfg_attr(any(test, feature = "testkit"), serde(rename = "w"))]
    #[value(rename = "w")]
    pub width: f64,
    #[cfg_attr(any(test, feature = "testkit"), serde(rename = "h"))]
    #[value(rename = "h")]
    pub height: f64,
    pub rotation: f64,
}

#[derive(Clone, Debug, semio_framework_dsl_record_derive::DslRecord, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(deny_unknown_fields)]
pub struct PageMargins {
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
    pub left: f64,
}

#[derive(Clone, Debug, semio_framework_dsl_record_derive::DslRecord, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(deny_unknown_fields)]
pub struct PageColumns {
    pub count: u32,
    pub gutter: f64,
}

#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(deny_unknown_fields)]
pub struct Layer {
    #[dsl(defines = "layer")]
    pub id: String,
    pub name: String,
    pub visible: bool,
    pub locked: bool,
    #[cfg_attr(any(test, feature = "testkit"), serde(rename = "objectIds"))]
    #[value(rename = "objectIds")]
    pub object_ids: Vec<String>,
}

#[derive(Clone, Debug, semio_framework_dsl_record_derive::DslEnum, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "testkit"), serde(tag = "kind", deny_unknown_fields))]
#[value(tag = "kind", deny_unknown_fields)]
pub enum Frame {
    #[cfg_attr(any(test, feature = "testkit"), serde(rename = "rect"))]
    #[value(rename = "rect")]
    Rect {
        #[dsl(defines = "frame")]
        id: String,
        #[cfg_attr(any(test, feature = "testkit"), serde(rename = "layerId"))]
        #[value(rename = "layerId")]
        #[dsl(refs = "layer")]
        layer_id: String,
        #[dsl(block)]
        bounds: LayoutBounds,
        locked: Option<bool>,
        visible: Option<bool>,
        fill: Option<[f32; 4]>,
        stroke: Option<[f32; 4]>,
    },
    #[cfg_attr(any(test, feature = "testkit"), serde(rename = "text"))]
    #[value(rename = "text")]
    Text {
        #[dsl(defines = "frame")]
        id: String,
        #[cfg_attr(any(test, feature = "testkit"), serde(rename = "layerId"))]
        #[value(rename = "layerId")]
        #[dsl(refs = "layer")]
        layer_id: String,
        #[dsl(block)]
        bounds: LayoutBounds,
        locked: Option<bool>,
        visible: Option<bool>,
        #[cfg_attr(any(test, feature = "testkit"), serde(rename = "storyId"))]
        #[value(rename = "storyId")]
        #[dsl(refs = "story")]
        story_id: String,
        #[cfg_attr(any(test, feature = "testkit"), serde(rename = "threadNext"))]
        #[value(rename = "threadNext")]
        #[dsl(refs = "frame")]
        thread_next: Option<String>,
        columns: u32,
        #[dsl(block)]
        inset: LayoutRect,
        #[cfg_attr(any(test, feature = "testkit"), serde(rename = "wrapMode"))]
        #[value(rename = "wrapMode")]
        wrap_mode: String,
        #[cfg_attr(any(test, feature = "testkit"), serde(rename = "verticalAlign", default, skip_serializing_if = "Option::is_none"))]
        #[value(rename = "verticalAlign", default, skip_serializing_if = "Option::is_none")]
        vertical_align: Option<String>,
    },
    #[cfg_attr(any(test, feature = "testkit"), serde(rename = "image"))]
    #[value(rename = "image")]
    Image {
        #[dsl(defines = "frame")]
        id: String,
        #[cfg_attr(any(test, feature = "testkit"), serde(rename = "layerId"))]
        #[value(rename = "layerId")]
        #[dsl(refs = "layer")]
        layer_id: String,
        #[dsl(block)]
        bounds: LayoutBounds,
        locked: Option<bool>,
        visible: Option<bool>,
        #[cfg_attr(any(test, feature = "testkit"), serde(rename = "linkId"))]
        #[value(rename = "linkId")]
        #[dsl(refs = "link")]
        link_id: String,
    },
    #[cfg_attr(any(test, feature = "testkit"), serde(rename = "card"))]
    #[value(rename = "card")]
    Card {
        #[dsl(defines = "frame")]
        id: String,
        #[cfg_attr(any(test, feature = "testkit"), serde(rename = "layerId"))]
        #[value(rename = "layerId")]
        #[dsl(refs = "layer")]
        layer_id: String,
        #[dsl(block)]
        bounds: LayoutBounds,
        locked: Option<bool>,
        visible: Option<bool>,
        #[cfg_attr(any(test, feature = "testkit"), serde(rename = "cardKind"))]
        #[value(rename = "cardKind")]
        card_kind: String,
        content: String,
        #[cfg_attr(any(test, feature = "testkit"), serde(rename = "linkId"))]
        #[value(rename = "linkId")]
        #[dsl(refs = "link")]
        link_id: Option<String>,
    },
}

impl Frame {
    pub fn id(&self) -> &str {
        match self {
            Frame::Rect { id, .. } | Frame::Text { id, .. } | Frame::Image { id, .. } | Frame::Card { id, .. } => id,
        }
    }

    pub fn bounds(&self) -> &LayoutBounds {
        match self {
            Frame::Rect { bounds, .. } | Frame::Text { bounds, .. } | Frame::Image { bounds, .. } | Frame::Card { bounds, .. } => bounds,
        }
    }

    pub fn kind_str(&self) -> &str {
        match self {
            Frame::Rect { .. } => "rect",
            Frame::Text { .. } => "text",
            Frame::Image { .. } => "image",
            Frame::Card { .. } => "card",
        }
    }

    pub fn visible(&self) -> bool {
        match self {
            Frame::Rect { visible, .. } | Frame::Text { visible, .. } | Frame::Image { visible, .. } | Frame::Card { visible, .. } => visible.unwrap_or(true),
        }
    }

    pub fn locked(&self) -> bool {
        match self {
            Frame::Rect { locked, .. } | Frame::Text { locked, .. } | Frame::Image { locked, .. } | Frame::Card { locked, .. } => locked.unwrap_or(false),
        }
    }

    pub fn layer_id(&self) -> &str {
        match self {
            Frame::Rect { layer_id, .. } | Frame::Text { layer_id, .. } | Frame::Image { layer_id, .. } | Frame::Card { layer_id, .. } => layer_id,
        }
    }

    /// 🔗️ The asset link an image or card frame draws.
    pub fn link_id(&self) -> Option<&str> {
        match self {
            Frame::Image { link_id, .. } => Some(link_id),
            Frame::Card { link_id, .. } => link_id.as_deref(),
            Frame::Rect { .. } | Frame::Text { .. } => None,
        }
    }
}

/// 🔒 A frame on a locked layer, or a frame that is itself locked, stays where it is.
pub fn frame_edits_blocked(document: &LayoutSnapshot, page: &Page, frame: &Frame) -> bool {
    frame.locked() || layer_locked(document, page, frame.layer_id())
}

/// 🔒 One bounded lookup in the page and its parent layer roster.
#[derive(Default, semio_framework_value::RetireOwned)]
pub struct LayerLockScan { phase: u8, index: usize, parent: usize }

/// 🪜️ Outcome of one page or parent layer lookup.
pub enum LayerLockStep { Progress, Locked, Editable }

impl LayerLockScan {
    /// 🔎️ Examines at most one layer or parent page per call.
    pub fn step(&mut self, document: &LayoutSnapshot, page: &Page, layer_id: &str) -> LayerLockStep {
        match self.phase {
            0 => {
                let Some(layer) = page.layers.get(self.index) else { self.phase = 1; self.index = 0; return LayerLockStep::Progress };
                self.index += 1;
                if layer.id == layer_id && layer.locked { LayerLockStep::Locked } else { LayerLockStep::Progress }
            },
            1 => {
                let Some(parent_id) = page.parent_page_id.as_deref() else { return LayerLockStep::Editable };
                let Some(parent) = document.parent_pages.get(self.index) else { return LayerLockStep::Editable };
                if parent.id.as_str() == parent_id { self.parent = self.index; self.phase = 2; self.index = 0; } else { self.index += 1; }
                LayerLockStep::Progress
            },
            2 => {
                let Some(layer) = document.parent_pages[self.parent].layers.get(self.index) else { return LayerLockStep::Editable };
                self.index += 1;
                if layer.id == layer_id && layer.locked { LayerLockStep::Locked } else { LayerLockStep::Progress }
            },
            _ => LayerLockStep::Editable,
        }
    }
}

/// 🔒 The layer is locked on this page, or on the page's parent when the frame is inherited.
pub fn layer_locked(document: &LayoutSnapshot, page: &Page, layer_id: &str) -> bool {
    let mut scan = LayerLockScan::default();
    loop { match scan.step(document, page, layer_id) { LayerLockStep::Progress => {}, LayerLockStep::Locked => return true, LayerLockStep::Editable => return false } }
}

#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(deny_unknown_fields)]
pub struct TextStyleRun {
    pub start: u64,
    pub end: u64,
    #[cfg_attr(any(test, feature = "testkit"), serde(rename = "paragraphStyleId"))]
    #[value(rename = "paragraphStyleId")]
    #[dsl(refs = "paragraph-style")]
    pub paragraph_style_id: Option<String>,
    #[cfg_attr(any(test, feature = "testkit"), serde(rename = "characterStyleId"))]
    #[value(rename = "characterStyleId")]
    #[dsl(refs = "character-style")]
    pub character_style_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(deny_unknown_fields)]
pub struct TextStory {
    #[dsl(defines = "story")]
    pub id: String,
    pub content: String,
    #[cfg_attr(any(test, feature = "testkit"), serde(rename = "styleRuns"))]
    #[value(rename = "styleRuns")]
    #[dsl(table)]
    pub style_runs: Vec<TextStyleRun>,
}

/// #️⃣ The reserved story character that shows the number of the page it stands on.
pub const PAGE_NUMBER: char = '\u{E000}';
/// 🔢️ The reserved story character that shows how many pages the document has.
pub const PAGE_COUNT: char = '\u{E001}';

#[derive(Clone, Debug, Default, semio_framework_dsl_record_derive::DslRecord, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(deny_unknown_fields)]
pub struct ParagraphStyle {
    #[dsl(defines = "paragraph-style")]
    pub id: String,
    pub name: String,
    #[cfg_attr(any(test, feature = "testkit"), serde(rename = "fontFamily"))]
    #[value(rename = "fontFamily")]
    pub font_family: String,
    #[cfg_attr(any(test, feature = "testkit"), serde(rename = "fontSize"))]
    #[value(rename = "fontSize")]
    pub font_size: f64,
    #[cfg_attr(any(test, feature = "testkit"), serde(rename = "fontWeight"))]
    #[value(rename = "fontWeight")]
    pub font_weight: u32,
    pub leading: f64,
    pub tracking: f64,
    pub alignment: String,
    #[cfg_attr(any(test, feature = "testkit"), serde(rename = "spaceBefore", default, skip_serializing_if = "Option::is_none"))]
    #[value(rename = "spaceBefore", default, skip_serializing_if = "Option::is_none")]
    pub space_before: Option<f64>,
    #[cfg_attr(any(test, feature = "testkit"), serde(rename = "spaceAfter", default, skip_serializing_if = "Option::is_none"))]
    #[value(rename = "spaceAfter", default, skip_serializing_if = "Option::is_none")]
    pub space_after: Option<f64>,
    #[cfg_attr(any(test, feature = "testkit"), serde(rename = "firstLineIndent", default, skip_serializing_if = "Option::is_none"))]
    #[value(rename = "firstLineIndent", default, skip_serializing_if = "Option::is_none")]
    pub first_line_indent: Option<f64>,
    #[cfg_attr(any(test, feature = "testkit"), serde(rename = "leftIndent", default, skip_serializing_if = "Option::is_none"))]
    #[value(rename = "leftIndent", default, skip_serializing_if = "Option::is_none")]
    pub left_indent: Option<f64>,
    #[cfg_attr(any(test, feature = "testkit"), serde(rename = "rightIndent", default, skip_serializing_if = "Option::is_none"))]
    #[value(rename = "rightIndent", default, skip_serializing_if = "Option::is_none")]
    pub right_indent: Option<f64>,
    #[cfg_attr(any(test, feature = "testkit"), serde(rename = "listKind", default, skip_serializing_if = "Option::is_none"))]
    #[value(rename = "listKind", default, skip_serializing_if = "Option::is_none")]
    pub list_kind: Option<String>,
    #[cfg_attr(any(test, feature = "testkit"), serde(rename = "listMarker", default, skip_serializing_if = "Option::is_none"))]
    #[value(rename = "listMarker", default, skip_serializing_if = "Option::is_none")]
    pub list_marker: Option<String>,
}

/// 🔤️ A named run-level style override (bold/italic/color emphasis) applied on top of a
/// {@link ParagraphStyle} via {@link TextStyleRun.character_style_id}. Unlike `ParagraphStyle`,
/// every field besides `id` is optional: a character style typically overrides only one or two
/// attributes and inherits the rest from the paragraph it's layered onto.
#[derive(Clone, Debug, semio_framework_dsl_record_derive::DslRecord, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(deny_unknown_fields)]
pub struct CharacterStyle {
    #[dsl(defines = "character-style")]
    pub id: String,
    pub name: Option<String>,
    #[cfg_attr(any(test, feature = "testkit"), serde(rename = "fontFamily"))]
    #[value(rename = "fontFamily")]
    pub font_family: Option<String>,
    #[cfg_attr(any(test, feature = "testkit"), serde(rename = "fontSize"))]
    #[value(rename = "fontSize")]
    pub font_size: Option<f64>,
    #[cfg_attr(any(test, feature = "testkit"), serde(rename = "fontWeight"))]
    #[value(rename = "fontWeight")]
    pub font_weight: Option<u32>,
    pub italic: Option<bool>,
    pub color: Option<[f32; 4]>,
    pub tracking: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(deny_unknown_fields)]
pub struct ImageLink {
    #[dsl(defines = "link")]
    pub id: String,
    pub path: String,
    /// 🔏️ A `blake3:` address identifies original stored bytes. Other digests describe the link.
    pub hash: String,
    pub width: u32,
    pub height: u32,
    pub dpi: u32,
    #[cfg_attr(any(test, feature = "testkit"), serde(rename = "colorProfile"))]
    #[value(rename = "colorProfile")]
    pub color_profile: Option<String>,
    pub state: Option<String>,
    #[cfg_attr(any(test, feature = "testkit"), serde(rename = "proxyDataUrl"))]
    #[value(rename = "proxyDataUrl")]
    pub proxy_data_url: Option<String>,
    #[cfg_attr(any(test, feature = "testkit"), serde(rename = "artifactKind", default))]
    #[value(rename = "artifactKind", default, skip_serializing_if = "String::is_empty")]
    pub artifact_kind: String,
    #[cfg_attr(any(test, feature = "testkit"), serde(rename = "artifactRef", default))]
    #[value(rename = "artifactRef", default, skip_serializing_if = "String::is_empty")]
    pub artifact_ref: String,
}

#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(deny_unknown_fields)]
pub struct PageOverride {
    #[cfg_attr(any(test, feature = "testkit"), serde(rename = "objectId"))]
    #[value(rename = "objectId")]
    #[dsl(refs = "frame")]
    pub object_id: String,
    #[dsl(block)]
    pub bounds: Option<LayoutBounds>,
    pub visible: Option<bool>,
    pub locked: Option<bool>,
}

#[derive(Clone, Debug, semio_framework_dsl_record_derive::DslRecord, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(deny_unknown_fields)]
pub struct ParentPage {
    #[dsl(defines = "parent-page")]
    pub id: String,
    pub name: String,
    pub width: f64,
    pub height: f64,
    #[cfg_attr(any(test, feature = "testkit"), serde(rename = "layerIds"))]
    #[value(rename = "layerIds")]
    pub layer_ids: Vec<String>,
    #[dsl(table)]
    pub layers: Vec<Layer>,
    #[dsl(statements, block)]
    pub frames: Vec<Frame>,
}

/// 🧺️ A named set of one page's frames that act as one; `parent_id` nests it in another group of the page. A page keeps its groups ascending by id and every group's frames ascending by id.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_dsl_record_derive::DslRecord, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(deny_unknown_fields)]
pub struct FrameGroup {
    pub id: String,
    pub name: String,
    #[cfg_attr(any(test, feature = "testkit"), serde(rename = "parentId"))]
    #[value(rename = "parentId")]
    pub parent_id: Option<String>,
    #[cfg_attr(any(test, feature = "testkit"), serde(rename = "frameIds"))]
    #[value(rename = "frameIds")]
    pub frame_ids: Vec<String>,
}

#[derive(Clone, Debug, semio_framework_dsl_record_derive::DslRecord, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(deny_unknown_fields)]
pub struct Page {
    pub id: String,
    pub name: String,
    #[cfg_attr(any(test, feature = "testkit"), serde(rename = "spreadId"))]
    #[value(rename = "spreadId")]
    #[dsl(refs = "spread")]
    pub spread_id: String,
    #[cfg_attr(any(test, feature = "testkit"), serde(rename = "parentPageId"))]
    #[value(rename = "parentPageId")]
    #[dsl(refs = "parent-page")]
    pub parent_page_id: Option<String>,
    pub width: f64,
    pub height: f64,
    #[dsl(block)]
    pub margins: PageMargins,
    #[dsl(block)]
    pub columns: PageColumns,
    #[dsl(table)]
    pub guides: Vec<LayoutRect>,
    #[cfg_attr(any(test, feature = "testkit"), serde(rename = "layerIds"))]
    #[value(rename = "layerIds")]
    pub layer_ids: Vec<String>,
    #[dsl(table)]
    pub layers: Vec<Layer>,
    #[dsl(statements, block)]
    pub frames: Vec<Frame>,
    #[dsl(table)]
    pub overrides: Vec<PageOverride>,
    #[cfg_attr(any(test, feature = "testkit"), serde(default, skip_serializing_if = "Vec::is_empty"))]
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    #[dsl(table)]
    pub groups: Vec<FrameGroup>,
    #[cfg_attr(any(test, feature = "testkit"), serde(rename = "backgroundDrawing", default, skip_serializing_if = "Option::is_none"))]
    #[value(rename = "backgroundDrawing", default, skip_serializing_if = "Option::is_none")]
    pub background_drawing: Option<LayoutDrawingMember>,
}

#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(deny_unknown_fields)]
pub struct Spread {
    #[dsl(defines = "spread")]
    pub id: String,
    pub name: String,
    #[cfg_attr(any(test, feature = "testkit"), serde(rename = "pageIds"))]
    #[value(rename = "pageIds")]
    pub page_ids: Vec<String>,
}

#[derive(Clone, Debug, semio_framework_dsl_record_derive::DslRecord, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive, semio_framework_value::SnapshotProjection, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(deny_unknown_fields, by_value_projection)]
pub struct GridSettings {
    #[cfg_attr(any(test, feature = "testkit"), serde(rename = "baselineGrid"))]
    #[value(rename = "baselineGrid")]
    pub baseline_grid: f64,
    #[cfg_attr(any(test, feature = "testkit"), serde(rename = "baselineOffset"))]
    #[value(rename = "baselineOffset")]
    pub baseline_offset: f64,
    #[cfg_attr(any(test, feature = "testkit"), serde(rename = "snapToBaseline"))]
    #[value(rename = "snapToBaseline")]
    pub snap_to_baseline: bool,
}

/// 📥️ The stdio kinds a layout is imported from; every kind spec and editor choice reads this list.
pub const LAYOUT_IMPORT_STDIO_KINDS: &[&str] = &["stdio.dwg", "stdio.dxf", "stdio.idml", "stdio.json", "stdio.pdf", "stdio.step", "stdio.svg"];
/// 📤️ The stdio kinds a layout is exported to.
pub const LAYOUT_EXPORT_STDIO_KINDS: &[&str] = &["stdio.dwg", "stdio.dxf", "stdio.idml", "stdio.json", "stdio.pdf", "stdio.png", "stdio.step", "stdio.svg"];

/// 🗂️ This artifact's `ArtifactKindSpec` — stitched into the app manifest by
/// `crate::editor::layout::create_layout_app`'s `🔖️Manifest` region.
pub fn artifact_kind() -> ArtifactKindSpec {
    ArtifactKindSpec {
        id: "2d.layout".into(),
        label: semio_ui_locale::LocalizedLabel::native("Layout", "Layout"),
        source_format: LAYOUT_DOCUMENT_SCHEMA.into(),
        component_kind: "layout".into(),
        dimension: "2d".into(),
        media_capability: OsMediaCapability::MeshOnly,
        media_type: MediaType { class: MediaClass::TwoD, form: MediaForm::Vector },
        schema: LAYOUT_DOCUMENT_SCHEMA.into(),
        export_formats: vec![],
        import_formats: vec![],
        export_stdio_kinds: LAYOUT_EXPORT_STDIO_KINDS.iter().map(|kind| (*kind).into()).collect(),
        import_stdio_kinds: LAYOUT_IMPORT_STDIO_KINDS.iter().map(|kind| (*kind).into()).collect(),
    }
}

impl Identified<String> for Page {
    fn id(&self) -> &String {
        &self.id
    }
}

impl Identified<String> for TextStory {
    fn id(&self) -> &String {
        &self.id
    }
}

impl Identified<String> for ImageLink {
    fn id(&self) -> &String {
        &self.id
    }
}

impl Identified<String> for ParagraphStyle {
    fn id(&self) -> &String {
        &self.id
    }
}

impl Identified<String> for CharacterStyle {
    fn id(&self) -> &String {
        &self.id
    }
}

impl Identified<String> for ParentPage {
    fn id(&self) -> &String {
        &self.id
    }
}

impl Identified<String> for Spread {
    fn id(&self) -> &String {
        &self.id
    }
}

/// 🔑️ List-delta rows key themselves by their id.
impl protocol::list_delta::Keyed for Page {
    type Key = String;
    fn key(&self) -> String {
        self.id.clone()
    }
}

impl protocol::list_delta::Keyed for TextStory {
    type Key = String;
    fn key(&self) -> String {
        self.id.clone()
    }
}

impl protocol::list_delta::Keyed for ImageLink {
    type Key = String;
    fn key(&self) -> String {
        self.id.clone()
    }
}

impl protocol::list_delta::Keyed for ParagraphStyle {
    type Key = String;
    fn key(&self) -> String {
        self.id.clone()
    }
}

impl protocol::list_delta::Keyed for CharacterStyle {
    type Key = String;
    fn key(&self) -> String {
        self.id.clone()
    }
}

impl protocol::list_delta::Keyed for ParentPage {
    type Key = String;
    fn key(&self) -> String {
        self.id.clone()
    }
}

impl protocol::list_delta::Keyed for Spread {
    type Key = String;
    fn key(&self) -> String {
        self.id.clone()
    }
}

impl protocol::list_delta::Keyed for Layer {
    type Key = String;
    fn key(&self) -> String {
        self.id.clone()
    }
}

impl protocol::list_delta::Keyed for PageOverride {
    type Key = String;
    fn key(&self) -> String {
        self.object_id.clone()
    }
}

/// 🗂️ Re-derives what a page's frames and layers fix: the layer id list and every layer's frames in paint order.
pub fn derive_page_layers(page: &mut Page) {
    page.layer_ids = page.layers.iter().map(|layer| layer.id.clone()).collect();
    for layer in &mut page.layers {
        layer.object_ids = page.frames.iter().filter(|frame| frame.layer_id() == layer.id).map(|frame| frame.id().to_string()).collect();
    }
}

/// 🗂️ The frame placed on `layer_id`.
pub fn frame_in_layer(frame: &Frame, layer_id: &str) -> Frame {
    let mut next = frame.clone();
    set_frame_layer(&mut next, layer_id);
    next
}

pub fn set_frame_layer(frame: &mut Frame, layer_id: &str) {
    match frame {
        Frame::Rect { layer_id: slot, .. } | Frame::Text { layer_id: slot, .. } | Frame::Image { layer_id: slot, .. } | Frame::Card { layer_id: slot, .. } => *slot = layer_id.to_string(),
    }
}

/// 🔢️ A label number in both locales, `(en, de)`: rounded to two decimals, trailing zeros dropped, German decimal comma.
pub fn layout_label_number(value: f64) -> (String, String) {
    let rounded = (value * 100.0).round() / 100.0;
    let text = format!("{:.2}", if rounded == 0.0 { 0.0 } else { rounded });
    let en = text.trim_end_matches('0').trim_end_matches('.').to_string();
    let de = en.replace('.', ",");
    (en, de)
}

/// 🔠️ A label's counted frames, `(en, de)`: "1 frame" / "1 Rahmen", "3 frames" / "3 Rahmen".
pub fn layout_label_frames(count: usize) -> (String, String) {
    match count {
        1 => ("1 frame".to_string(), "1 Rahmen".to_string()),
        count => (format!("{count} frames"), format!("{count} Rahmen")),
    }
}

/// 🚧️ All fallible layout-engine operations funnel through this — document parsing, scene/hit-test
/// resolution, and export (SVG/PDF/PNG/zip package). Relocated from the deleted `⚙️engine` (ticket
/// 26/08/12/ENGINELESS-ARTIFACTS-AND-APP-STATE-MACHINES); the app engine's scene/export functions
/// (`✏️editor/⚙️engine`) reach it by qualified path — an app depending on its artifact is normal
/// direction, not a layering violation.
#[derive(Debug)]
pub enum LayoutError {
    Json(semio_framework_value::ValueError),
    UnexpectedSchema(String),
    PageNotFound(String),
    Io(std::io::Error),
    Svg(String),
}

impl std::fmt::Display for LayoutError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Json(error) => write!(formatter, "json: {error}"),
            Self::UnexpectedSchema(schema) => write!(formatter, "unexpected schema {schema}"),
            Self::PageNotFound(page) => write!(formatter, "page {page} not found"),
            Self::Io(error) => write!(formatter, "io: {error}"),
            Self::Svg(message) => write!(formatter, "svg: {message}"),
        }
    }
}

impl std::error::Error for LayoutError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Json(error) => Some(error),
            Self::Io(error) => Some(error),
            Self::UnexpectedSchema(_) | Self::PageNotFound(_) | Self::Svg(_) => None,
        }
    }
}

impl From<semio_framework_value::ValueError> for LayoutError {
    fn from(error: semio_framework_value::ValueError) -> Self {
        Self::Json(error)
    }
}

impl From<std::io::Error> for LayoutError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}



//#region 🪢️TaxonomyMounts
#[path = "💡️inferences/🦀️.rs"]
pub mod inferences;
#[path = "."]
pub mod io {
    #[path = "."]
    pub mod binary {
        #[path = "../🚪️io/💾️binary/📸️snapshot/🦀️.rs"]
        pub mod snapshot;
    }
    #[path = "."]
    pub mod sqlite {
        #[path = "../🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs"]
        pub mod snapshot;
    }
    #[path = "."]
    pub mod text {
        #[path = "../🚪️io/📝️text/📸️snapshot/🦀️.rs"]
        pub mod snapshot;
    }
}
#[path = "📸️snapshot/🦀️.rs"]
pub mod snapshot;
//#endregion 🪢️TaxonomyMounts

/// 🔑️ Frames key their list deltas by frame id.
impl protocol::list_delta::Keyed for Frame {
    type Key = String;
    fn key(&self) -> String {
        self.id().to_string()
    }
}



#[path = "🧺️groups/🦀️.rs"]
pub mod groups;

#[path = "✅️validation/🦀️.rs"]
pub mod validation;

#[path = "✂️story-splice/🦀️.rs"]
pub mod story_splice;

#[path="🟰️equality/🦀️.rs"]
pub mod equality;



#[cfg(any(test,feature="testkit"))]
impl serde::Serialize for LayoutDrawingMember{fn serialize<S:serde::Serializer>(&self,serializer:S)->Result<S::Ok,S::Error>{serde::Serialize::serialize(&serde_json::Value::from(&self.to_value()),serializer)}}
#[cfg(any(test,feature="testkit"))]
impl<'de> serde::Deserialize<'de> for LayoutDrawingMember{fn deserialize<D:serde::Deserializer<'de>>(deserializer:D)->Result<Self,D::Error>{let value=<serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;Self::from_value(Value::from(value)).map_err(serde::de::Error::custom)}}

/// 🖼️ Borrows the selected owner's single Canvas descriptor without lowering a scene.

/// 📐️ Edits only the copied mutation payload's canvas dimensions through its original child owner.


/// 🪪️ Retargets an independently editable page child using only existing source identity and page metadata.

/// 📄️ Mints a genuine independently editable page child for newly imported canonical content.


#[path="🪆️drawing/🦀️.rs"]
pub mod drawing_member;
pub use drawing_member::{LayoutDrawingMember,LayoutDrawingBirthSource,LayoutDrawingBirth,LayoutImportBundle,drawing_member_at,drawing_read_demand,drawing_read_at,DrawingReadAdvance};
