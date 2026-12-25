//! 🧩️ Assemble display list of the layout scene: the assembly of one page display list from frames, stories, drawings, guides and layers. See [`super`].

use super::*;
use std::cell::OnceCell;
use std::collections::{HashMap, HashSet};
use semio_s_artifact_layout_layout_model::{ImageLink, ResolvedFrameRef, resolve_page_sources};

#[cfg(test)]
thread_local! {
    pub(super) static ROWS_INDEXED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// 📇️ The stories and links of one snapshot by id, each indexed on the first lookup of an assembled list.
struct Rows<'a> {
    doc: &'a LayoutSnapshot,
    stories: OnceCell<HashMap<&'a str, usize>>,
    links: OnceCell<HashMap<&'a str, &'a ImageLink>>,
}

impl<'a> Rows<'a> {
    fn new(doc: &'a LayoutSnapshot) -> Self {
        Self { doc, stories: OnceCell::new(), links: OnceCell::new() }
    }

    fn index<V: Copy>(rows: impl Iterator<Item = (&'a str, V)>) -> HashMap<&'a str, V> {
        let mut index = HashMap::new();
        for (id, row) in rows {
            #[cfg(test)]
            ROWS_INDEXED.with(|count| count.set(count.get() + 1));
            index.entry(id).or_insert(row);
        }
        index
    }

    fn story(&self, id: &str) -> Option<(usize, &'a TextStory)> {
        let index = self.stories.get_or_init(|| Self::index(self.doc.stories.iter().enumerate().map(|(row, story)| (story.id.as_str(), row))));
        index.get(id).map(|&row| (row, &self.doc.stories[row]))
    }

    fn link(&self, id: &str) -> Option<&'a ImageLink> {
        self.links.get_or_init(|| Self::index(self.doc.links.iter().map(|link| (link.id.as_str(), link)))).get(id).copied()
    }
}

//#region ⚙️Scene
pub(super) fn assemble_display_list(engine: Option<&mut LayoutEngine>, doc: &LayoutSnapshot, page: &Page, active_page_id: &str, selected_ids: &[String], hovered_id: Option<&str>, chrome_blueprint: bool, proxy_band: bool, camera_x: f64, camera_y: f64, zoom: f64, deferred:bool, preview:Option<&semio_s_artifact_layout_layout_model::FrameBoundsPreview>) -> DisplayList {
    let selected_ids: HashSet<&str> = selected_ids.iter().map(String::as_str).collect();
    let include_all = engine.is_some();
    let preview = if include_all { None } else { preview };
    let resolved = resolve_page_sources(doc, page, preview, |id, bounds| {
        include_all || hovered_id == Some(id) || selected_ids.contains(id) || !outside_interactive_view(bounds, camera_x, camera_y, zoom)
    });
    let mut list = assemble_display_list_items(engine, doc, page, active_page_id, &selected_ids, hovered_id, chrome_blueprint, proxy_band, resolved, deferred);
    if zoom.is_finite() && zoom > 0.0 {
        for card in &mut list.cards {
            card.pixels_per_unit = (zoom * 2.0) as f32;
        }
    }
    list
}

/// 🧩️ Builds one bounded frame or background batch using the same scene primitives as the full page.
pub(super) fn assemble_display_list_items<'a>(mut engine: Option<&mut LayoutEngine>, doc: &LayoutSnapshot, page: &Page, active_page_id: &str, selected_ids: &HashSet<&str>, hovered_id: Option<&str>, chrome_blueprint: bool, proxy_band: bool, resolved: impl IntoIterator<Item = ResolvedFrameRef<'a>>, deferred:bool) -> DisplayList {
    let source_page_index=deferred.then(||doc.pages.iter().position(|candidate|candidate.id==page.id)).flatten();
    let mut rects = Vec::new();
    let mut text_runs = Vec::new();
    let mut images = Vec::new();
    let mut guides = Vec::new();
    let mut cards = Vec::new();
    let links = super::cards::CardLinks::new(doc);
    if chrome_blueprint && page.id == active_page_id && !deferred {
        guides.extend((0..).map_while(|index| page_guide_at(page, index)).map(|(kind, rect)| {
            DisplayGuide { rect, kind: kind.into() }
        }));
        if engine.is_some() && !proxy_band && doc.grid.snap_to_baseline && doc.grid.baseline_grid > 0.0 {
            let mut y = doc.grid.baseline_offset;
            while y < page.height {
                guides.push(DisplayGuide { rect: LayoutRect { x: 0.0, y, width: page.width, height: 0.0 }, kind: "baseline".into() });
                y += doc.grid.baseline_grid;
            }
        }
    }

    let parent_layers = page.parent_page_id.as_deref()
        .and_then(|id| doc.parent_pages.iter().find(|parent| parent.id == id))
        .map_or(&[][..], |parent| parent.layers.as_slice());
    let mut next_stack = 1u32;
    let lookup = Rows::new(doc);
    for item in resolved {
        let layers = if item.parent { parent_layers } else { &page.layers };
        if !item.visible() || layers.iter().any(|layer| layer.id == item.frame.layer_id() && !layer.visible) {
            continue;
        }
        let selected = selected_ids.contains(item.frame.id());
        let hovered = hovered_id.is_some_and(|id| id == item.frame.id());
        let stack = next_stack;
        next_stack += 1;
        let rect_from = rects.len();
        let image_from = images.len();
        let text_from = text_runs.len();
        let card_from = cards.len();
        let bounds = item.bounds();
        match item.frame {
            Frame::Rect { id, fill, stroke, .. } => {
                rects.push(bounds_to_display_rect(id, bounds, item.inherited, selected, hovered, *fill, stroke.or(if chrome_blueprint && item.inherited { Some([0.4, 0.5, 0.7, 0.8]) } else { None })));
            }
            Frame::Text { id, story_id, inset, .. } => {
                if chrome_blueprint {
                    rects.push(bounds_to_display_rect(id, bounds, item.inherited, selected, hovered, None, Some([0.2, 0.55, 0.9, 0.9])));
                }
                if !proxy_band || deferred {
                    if let Some((story_index,story)) = lookup.story(story_id) {
                        if deferred{let paragraph=default_paragraph(doc);text_runs.push(DisplayTextRun{deferred:Some(display_list_and_hit_testing::DisplayParagraph{page_index:source_page_index,parent:item.parent,frame_index:item.frame_index,story:story_index,width:(bounds.width.min(inset.x+inset.width)-inset.x.max(0.0)).max(0.0),height:(bounds.height.min(inset.y+inset.height)-inset.y.max(0.0)).max(0.0),bars:proxy_band}),rotation:0.0,center:[0.0;2],object_id:id.clone(),glyphs:Vec::new(),content:String::new(),origin_x:(bounds.x+inset.x.max(0.0))as f32,origin_y:(bounds.y+inset.y.max(0.0))as f32,font_size:paragraph.font_size as f32,stack:0,color:[0.0,0.0,0.0,1.0]});}else{
                        let paragraph = default_paragraph(doc);
                        let base_x = (bounds.x + inset.x.max(0.0)) as f32;
                        let base_y = (bounds.y + inset.y.max(0.0)) as f32;
                        let font_size = paragraph.font_size as f32;
                        let glyphs = if let Some(engine) = engine.as_deref_mut() {
                            let frame_width = (bounds.width.min(inset.x+inset.width)-inset.x.max(0.0)).max(1.0) as f32;
                            let frame_height = (bounds.height.min(inset.y+inset.height)-inset.y.max(0.0)).max(1.0) as f32;
                            if story.style_runs.is_empty() {
                                let (shaped, _overset) = layout_story_in_frame(engine, story, &paragraph, frame_width, frame_height);
                                shaped.glyphs.iter().map(|glyph| DisplayGlyph { font: glyph.font, glyph_id: glyph.glyph_id as u32, font_size, x: base_x + glyph.x, y: base_y + glyph.y, color: DisplayColor([0.0, 0.0, 0.0, 1.0]), italic: false }).collect()
                            } else {
                                story_run_glyphs(engine, doc, story, &paragraph, frame_width, frame_height, base_x, base_y)
                            }
                        } else {
                            Vec::new()
                        };
                        let (origin_x, origin_y) = glyphs.first().map(|glyph| (glyph.x, glyph.y - font_size)).unwrap_or((base_x, base_y));
                        if glyphs.is_empty() && !story.style_runs.is_empty() {
                            let mut pen = base_x;
                            for (index, span) in style_spans(story, &paragraph, doc).into_iter().enumerate() {
                                if span.start >= span.end || !story.content.is_char_boundary(span.start) || !story.content.is_char_boundary(span.end) {
                                    continue;
                                }
                                let slice = story.content[span.start..span.end].to_string();
                                if slice.is_empty() {
                                    continue;
                                }
                                let chars = slice.chars().count() as f32;
                                text_runs.push(DisplayTextRun { deferred: None, rotation: 0.0, center: [0.0; 2], object_id: format!("{id}.span.{index}"), glyphs: Vec::new(), content: slice, origin_x: pen, origin_y: base_y, font_size: span.font_size, stack: 0, color: span.color.0 });
                                pen += span.font_size * chars * 0.6 + span.tracking * chars;
                            }
                        } else {
                            text_runs.push(DisplayTextRun { deferred: None, rotation: 0.0, center: [0.0; 2], object_id: id.clone(), glyphs, content: story.content.clone(), origin_x, origin_y, font_size, stack: 0, color: [0.0, 0.0, 0.0, 1.0] });
                        }
                        }
                    }
                }
            }
            Frame::Card { id, card_kind, content, link_id, .. } => {
                if chrome_blueprint {
                    rects.push(bounds_to_display_rect(id, bounds, item.inherited, selected, hovered, None, Some([0.45, 0.3, 0.75, 0.9])));
                }
                cards.push(DisplayCard::linked(&links, id, bounds, card_kind, content, link_id.as_deref()));
            }
            Frame::Image { id, link_id, .. } => {
                let link = lookup.link(link_id);
                let proxy_data_url = link.and_then(|link| link.proxy_data_url.as_ref()).filter(|url| !url.is_empty()).cloned();
                let has_proxy = proxy_data_url.is_some();
                let original = link.filter(|link| link.state.as_deref() != Some("missing") && link.hash.starts_with("blake3:")).map(|link| (link.id.clone(), link.hash.clone()));
                let placeholder = link.is_none_or(|l| l.state.as_deref() == Some("missing") || (l.proxy_data_url.is_none() && !l.hash.starts_with("blake3:")));
                if chrome_blueprint {
                    rects.push(bounds_to_display_rect(id, bounds, item.inherited, selected, hovered, None, Some([0.85, 0.45, 0.2, 0.9])));
                }
                let deferred_drawing = !proxy_band && !has_proxy
                    && link.is_some_and(|link| link_references_document_drawing(doc, link));
                let preview = if proxy_band || has_proxy || deferred_drawing { String::new() } else { link.map(|link| preview_mark(&link.artifact_kind)).unwrap_or_default() };
                images.push(DisplayImage { drawing_bounds:deferred_drawing.then_some([bounds.x,bounds.y,bounds.width,bounds.height,bounds.rotation]), object_id: id.clone(), x: bounds.x as f32, y: bounds.y as f32, width: bounds.width as f32, height: bounds.height as f32, rotation: bounds.rotation as f32, placeholder, proxy_data_url, original, preview, stack: 0 });
                if !deferred_drawing && !proxy_band && !has_proxy {
                    if let Some(kind) = link.and_then(|link| (!link.artifact_kind.is_empty()).then(|| link.artifact_kind.clone())) {
                        let glyphs = placed_kind_glyphs(engine.as_deref_mut(), doc, bounds, &kind);
                        text_runs.push(DisplayTextRun { deferred: None, rotation: 0.0, center: [0.0; 2], object_id: id.clone(), glyphs, content: kind, origin_x: bounds.x as f32 + 4.0, origin_y: bounds.y as f32 + 4.0, font_size: 11.0, stack: 0, color: [0.0, 0.0, 0.0, 1.0] });
                    }
                }
            }
        }
        for rect in &mut rects[rect_from..] {
            rect.stack = stack;
        }
        for image in &mut images[image_from..] {
            image.stack = stack;
        }
        for card in &mut cards[card_from..] {
            card.stack = stack;
        }
        for run in &mut text_runs[text_from..] {
            run.stack = stack;
            run.rotation = bounds.rotation as f32;
            run.center = [(bounds.x + bounds.width * 0.5) as f32, (bounds.y + bounds.height * 0.5) as f32];
        }
    }

    DisplayList { page_id: page.id.clone(), page_width: page.width as f32, page_height: page.height as f32, strokes: Vec::new(), frame_strokes: Vec::new(), rects, text_runs, images, guides, cards }
}
//#endregion ⚙️Scene
