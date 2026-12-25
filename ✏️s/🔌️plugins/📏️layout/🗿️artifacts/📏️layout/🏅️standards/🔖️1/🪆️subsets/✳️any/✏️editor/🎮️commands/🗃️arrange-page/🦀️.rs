//! 🗃️ `arrangePage` — duplicates, deletes or moves one page.

use crate::config::{LayoutConfig, LayoutConfigMutation};
use crate::faults::{ARRANGEMENT_UNKNOWN, LAST_PAGE, PAGE_AT_END, PAGE_AT_START, PAGE_UNKNOWN};
use crate::selection_scope::Arranged;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::{derive_page_layers, Frame, Page};
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use semio_s_artifact_layout_layout_mutations_content::create_page::CreatePage;
use semio_s_artifact_layout_layout_mutations_content::delete_page::DeletePage;
use semio_s_artifact_layout_layout_mutations_content::reorder_pages::ReorderPages;
use semio_s_artifact_layout_layout_mutations_frames::update_text_frame::UpdateTextFrame;

/// 🗃️ Every page operation: its value, labels and icon.
pub const PAGE_OPERATIONS: [(&str, &str, &str, &str); 4] = [("duplicate", "Duplicate Page", "Seite duplizieren", "copy"), ("delete", "Delete Page", "Seite löschen", "trash"), ("move-up", "Move Page Up", "Seite nach oben", "arrow-up"), ("move-down", "Move Page Down", "Seite nach unten", "arrow-down")];

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "arrange-page")]
pub struct ArrangePage {
    pub operation: String,
    #[value(default)]
    pub page_id: Option<String>,
}

/// 📄️ The copy of `page` with new frame ids; threads inside the page follow the copies, threads out of it are cut and a page Drawing is not copied.
fn page_copy(page: &Page, mint: &impl Fn(&str, &str) -> Result<String, Fault>) -> Result<Page, Fault> {
    let ids = page.frames.iter().map(|frame| Ok((frame.id().to_string(), mint("frame", frame.id())?))).collect::<Result<Vec<_>, Fault>>()?;
    let copy_id = |source: &str| ids.iter().find(|pair| pair.0 == source).map(|pair| pair.1.clone());
    let mut copy = page.clone();
    copy.id = mint("page", &page.id)?;
    copy.name = format!("{} (2)", page.name);
    copy.background_drawing = None;
    copy.frames = page
        .frames
        .iter()
        .zip(&ids)
        .map(|(frame, (_, id))| {
            let thread = match frame {
                Frame::Text { thread_next: Some(next), .. } => copy_id(next),
                _ => None,
            };
            crate::duplicate_selection::copy_of(frame, id, (0.0, 0.0), thread)
        })
        .collect();
    for group in &mut copy.groups {
        group.frame_ids = group.frame_ids.iter().filter_map(|id| copy_id(id)).collect();
        group.frame_ids.sort();
    }
    derive_page_layers(&mut copy);
    Ok(copy)
}

/// ✂️ Cuts every thread that runs from another page into `page`, which would otherwise keep the page from being deleted.
fn cut_incoming_threads(document: &LayoutSnapshot, page: &Page) -> Vec<LayoutMutation> {
    document
        .pages
        .iter()
        .filter(|other| other.id != page.id)
        .flat_map(|other| other.frames.iter().map(move |frame| (other, frame)))
        .filter_map(|(other, frame)| match frame {
            Frame::Text { id, story_id, thread_next: Some(next), inset, vertical_align, .. } if page.frames.iter().any(|held| held.id() == next) => Some(LayoutMutation::UpdateTextFrame(UpdateTextFrame { page_id: other.id.clone(), frame_id: id.clone(), story_id: story_id.clone(), thread_next: None, inset_x: inset.x, inset_y: inset.y, inset_width: inset.width, inset_height: inset.height, vertical_align: vertical_align.clone() })),
            _ => None,
        })
        .collect()
}

/// 🗃️ The mutations of one page operation on the named page (else the first) and the page to show afterwards.
pub fn apply(payload: &ArrangePage, document: &LayoutSnapshot, mint: impl Fn(&str, &str) -> Result<String, Fault>) -> Result<(Arranged, Option<String>), Fault> {
    let at = match payload.page_id.as_deref().filter(|id| !id.is_empty()) {
        Some(id) => document.pages.iter().position(|page| page.id == id),
        None => (!document.pages.is_empty()).then_some(0),
    }
    .ok_or_else(|| PAGE_UNKNOWN.fault())?;
    let page = &document.pages[at];
    let mut arranged = Arranged::default();
    let focus = match payload.operation.as_str() {
        "duplicate" => {
            let copy = page_copy(page, &mint)?;
            let id = copy.id.clone();
            arranged.skipped = page.background_drawing.is_some();
            arranged.mutations.push(LayoutMutation::CreatePage(CreatePage { page: copy, index: Some(at + 1) }));
            Some(id)
        }
        "delete" => {
            if document.pages.len() == 1 {
                return Err(LAST_PAGE.fault());
            }
            arranged.mutations = cut_incoming_threads(document, page);
            arranged.mutations.push(LayoutMutation::DeletePage(DeletePage { id: page.id.clone() }));
            document.pages.get(at + 1).or_else(|| document.pages.get(at.wrapping_sub(1))).map(|page| page.id.clone())
        }
        "move-up" => {
            let to_index = at.checked_sub(1).ok_or_else(|| PAGE_AT_START.fault())?;
            arranged.mutations.push(LayoutMutation::ReorderPages(ReorderPages { id: page.id.clone(), to_index }));
            None
        }
        "move-down" => {
            if at + 1 == document.pages.len() {
                return Err(PAGE_AT_END.fault());
            }
            arranged.mutations.push(LayoutMutation::ReorderPages(ReorderPages { id: page.id.clone(), to_index: at + 1 }));
            None
        }
        _ => return Err(ARRANGEMENT_UNKNOWN.fault()),
    };
    Ok((arranged, focus))
}

/// 📄️ The dispatch without a window: the page operation alone.
pub fn handle(payload: &ArrangePage, doc: &ArtifactView<'_, LayoutSnapshot>, _cfg: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    let operation = doc.operation_optional();
    let (arranged, _) = apply(payload, doc.snapshot, |prefix, key| operation.ok_or_else(|| Fault::from("layout-arrange-page-operation-required"))?.entity_id(prefix, &format!("arrange-page:{key}")))?;
    Ok(arranged.emit(None))
}
