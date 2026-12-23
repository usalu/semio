//! 📎️ Converts a committed picked original into one Layout link and the frame that draws it: a card that reads its media type, else an image frame.

use semio_plugin::{AppOperationContext, EditorApp};
use semio_plugin::app::{ArtifactReservedToolInput, ArtifactReservedToolJobRequest};
use semio_s_artifact_layout_layout_model::{Frame, ImageLink, LayoutBounds, Page};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use semio_s_artifact_layout_layout_mutations_content::create_link::CreateLink;
use semio_s_artifact_layout_layout_mutations_frames::create_frame::CreateFrame;

use crate::{cards, LayoutPlayApp};

pub(super) fn committed_image_mutations(
    request: &ArtifactReservedToolJobRequest<EditorApp<LayoutPlayApp>>,
    target: [u64; 8],
    hash: [u8; 32],
    media_type: &str,
    width: u32,
    height: u32,
) -> Result<Vec<LayoutMutation>, &'static str> {
    let Some(ArtifactReservedToolInput::OriginalPicker { input }) = request.input.as_ref() else {
        return Err("layout original picker source disappeared");
    };
    let loan = input.loan();
    if loan.instance_id != request.app_instance_id || loan.document_id != request.parent_document_id
        || loan.base_revision != &request.canonical_base_revision
    {
        return Err("layout original picker authority changed");
    }
    let operation = AppOperationContext {
        app_instance_id: loan.instance_id,
        parent_document_id: request.parent_document_id.clone(),
        operation_id: loan.operation_id,
        generation: loan.generation,
        canonical_base_revision: request.canonical_base_revision,
        retained: request.retained,
        authoring_seed: request.authoring_seed.clone(),
    };
    let page_id = picker_page_id(request.snapshot.as_ref(), target)?;
    place_committed_image(request.snapshot.as_ref(), page_id, &operation, hash, media_type, width, height)
}

fn picker_page_id(snapshot: &LayoutSnapshot, target: [u64; 8]) -> Result<&str, &'static str> {
    if target[1..].iter().any(|word| *word != 0) { return Err("layout picker target changed") }
    let index = target[0].checked_sub(1).and_then(|value| usize::try_from(value).ok()).ok_or("layout picker page target is invalid")?;
    snapshot.pages.get(index).map(|page| page.id.as_str()).ok_or("layout picker page target is absent")
}

fn place_committed_image(
    snapshot: &LayoutSnapshot,
    page_id: &str,
    operation: &AppOperationContext,
    hash: [u8; 32],
    media_type: &str,
    width: u32,
    height: u32,
) -> Result<Vec<LayoutMutation>, &'static str> {
    let extension = match media_type {
        "image/png" => "png",
        "image/jpeg" => "jpg",
        "image/gif" => "gif",
        "image/webp" => "webp",
        _ => return Err("layout original image format is unsupported"),
    };
    let page = crate::canvas::page_or_first(snapshot, page_id).ok_or("layout image requires a page")?;
    let bounds = image_frame_bounds(page, width, height).ok_or("layout image dimensions or page margins are invalid")?;
    let link_id = operation.entity_id("link", "picked-image-link").map_err(|_| "layout image link authority is unavailable")?;
    let frame_id = operation.entity_id("frame", "picked-image-frame").map_err(|_| "layout image frame authority is unavailable")?;
    let mut mutations = Vec::with_capacity(3);
    let layer_id = crate::canvas::owning_layer(page, &mut mutations).ok_or("layout image requires an unlocked layer")?;
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut address = String::with_capacity(64);
    for byte in hash {
        address.push(char::from(HEX[usize::from(byte >> 4)]));
        address.push(char::from(HEX[usize::from(byte & 15)]));
    }
    mutations.push(LayoutMutation::CreateLink(CreateLink {
        index: None,
        link: ImageLink {
            id: link_id.clone(), path: format!("{address}.{extension}"), hash: format!("blake3:{address}"),
            width, height, dpi: 72, color_profile: None, state: Some("ready".into()), proxy_data_url: None,
            artifact_kind: String::new(), artifact_ref: String::new(),
        },
    }));
    let frame = match cards::for_media(media_type, "") {
        Some(card) => {
            let mut frame = cards::frame(card, frame_id, layer_id.clone(), bounds.x, bounds.y, Some(link_id));
            if let Frame::Card { bounds: placed, .. } = &mut frame {
                *placed = bounds;
            }
            frame
        }
        None => Frame::Image { id: frame_id, layer_id: layer_id.clone(), bounds, locked: None, visible: None, link_id },
    };
    mutations.push(LayoutMutation::CreateFrame(CreateFrame {
        page_id: page.id.clone(),
        frame,
        index: Some(page.frames.len()),
        layer_id: Some(layer_id),
    }));
    Ok(mutations)
}

fn image_frame_bounds(page: &Page, width: u32, height: u32) -> Option<LayoutBounds> {
    let width = f64::from(width);
    let height = f64::from(height);
    let x = page.margins.left;
    let y = page.margins.top;
    let page_width = page.width - x - page.margins.right;
    let page_height = page.height - y - page.margins.bottom;
    if width == 0.0 || height == 0.0 || ![x, y, page_width, page_height].into_iter().all(f64::is_finite)
        || page_width <= 0.0 || page_height <= 0.0
    {
        return None;
    }
    let scale = (page_width / width).min(page_height / height).min(1.0);
    Some(LayoutBounds { x, y, width: width * scale, height: height * scale, rotation: 0.0 })
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document;

    #[test]
    fn picker_target_addresses_the_original_page() {
        let mut snapshot = default_document();
        snapshot.pages.truncate(1);
        let mut second = snapshot.pages[0].clone();
        second.id = "page-picked".into();
        snapshot.pages.push(second);
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🔣️committed-image.json")).unwrap();
        for row in fixture["pickerTargets"].as_array().unwrap() {
            let target: [u64; 8] = std::array::from_fn(|index| row["target"][index].as_u64().unwrap());
            assert_eq!(picker_page_id(&snapshot, target).ok(), row["page"].as_str());
        }
    }

    #[test]
    fn places_the_committed_hash_with_original_pixels_and_fitted_frame() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🔣️committed-image.json")).unwrap();
        let mut snapshot = default_document();
        let page = &mut snapshot.pages[0];
        page.width = fixture["page"][0].as_f64().unwrap();
        page.height = fixture["page"][1].as_f64().unwrap();
        page.margins.top = fixture["margins"][0].as_f64().unwrap();
        page.margins.right = fixture["margins"][1].as_f64().unwrap();
        page.margins.bottom = fixture["margins"][2].as_f64().unwrap();
        page.margins.left = fixture["margins"][3].as_f64().unwrap();
        let page_id = page.id.clone();
        let operation = AppOperationContext {
            app_instance_id: 1, parent_document_id: "layout".into(), operation_id: 1, generation: 1,
            canonical_base_revision: [0; 32], retained: Default::default(), authoring_seed: "fixture".into(),
        };
        let expected_hash = fixture["hash"].as_str().unwrap();
        let hash = std::array::from_fn(|index| u8::from_str_radix(&expected_hash[index * 2..index * 2 + 2], 16).unwrap());
        for row in fixture["cases"].as_array().unwrap() {
            let width = row["pixels"][0].as_u64().unwrap() as u32;
            let height = row["pixels"][1].as_u64().unwrap() as u32;
            let result = place_committed_image(&snapshot, &page_id, &operation, hash, row["mime"].as_str().unwrap(), width, height);
            let Some(extent) = row["extent"].as_array() else { assert!(result.is_err()); continue; };
            let mutations = result.unwrap();
            let [.., LayoutMutation::CreateLink(created), LayoutMutation::CreateFrame(placed)] = mutations.as_slice() else { panic!("image link and frame required"); };
            assert_eq!(created.link.hash, format!("blake3:{expected_hash}"));
            assert_eq!(created.link.path, format!("{expected_hash}.{}", row["extension"].as_str().unwrap()));
            assert_eq!((created.link.width, created.link.height), (width, height));
            assert_eq!(placed.page_id, page_id);
            let card = cards::for_media(row["mime"].as_str().unwrap(), "");
            assert_eq!(placed.frame.kind_str(), if card.is_some() { "card" } else { "image" });
            assert_eq!(placed.frame.link_id(), Some(created.link.id.as_str()));
            let bounds = placed.frame.bounds();
            for (actual, expected) in [bounds.x, bounds.y, bounds.width, bounds.height].into_iter().zip(extent) {
                assert!((actual - expected.as_f64().unwrap()).abs() < 1e-10);
            }
        }
    }
}
