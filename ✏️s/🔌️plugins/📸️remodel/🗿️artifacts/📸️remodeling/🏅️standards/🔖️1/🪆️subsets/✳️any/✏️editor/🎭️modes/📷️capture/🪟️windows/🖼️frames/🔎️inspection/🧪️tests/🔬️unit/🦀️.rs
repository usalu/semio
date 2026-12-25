use super::*;
use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::inspection::{MatchPairsBuilder, INSPECTION_MIME, MATCH_PAIRS_ASSET_ID};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{default_remodeling_scene, durable_remodeling_asset, image_asset_child_handle, Float32Buffer, FrameRef, ImageAsset, MediaStream, SparseCloud};

fn text_of(shown: &Inspected) -> String {
    shown.controls.iter().map(semio_plugin::artifact_app_laws::built_carrier_text).collect()
}

#[test]
fn every_picture_kind_says_when_its_data_appears() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut scene = default_remodeling_scene();
    let cursor = RemodelingFrameCursor::default();
    let mut chosen = RemodelingTransient::default();
    assert!(inspection(&scene, &cursor, &chosen, Locale::En).expect("controls").is_none(), "nothing to inspect before sparse points");
    scene.results.sparse = Some(SparseCloud { points: Float32Buffer::from_f32_slice(&[0.0, 0.0, 1.0]), colors: None });
    for (picture, en, de) in [("depth", "once you run the reconstruction", "sobald die Rekonstruktion"), ("confidence", "once you run the reconstruction", "sobald die Rekonstruktion"), ("matches", "once you run the reconstruction", "sobald die Rekonstruktion")] {
        chosen.frame_picture = picture.into();
        for (locale, expected) in [(Locale::En, en), (Locale::De, de)] {
            let shown = inspection(&scene, &cursor, &chosen, locale).expect("controls").expect("inspection");
            assert!(shown.surface.is_none());
            assert!(text_of(&shown).contains(expected), "{picture}: {}", text_of(&shown));
        }
    }
}

/// 🧱️ A document of two 2048 by 1536 pictures and one matched pair of 200 correspondences; `noise` is the amplitude of
/// the per-pixel noise on a gradient.
fn scene_of_a_pair(noise: u32) -> RemodelingSnapshot {
    let mut scene = default_remodeling_scene();
    let mut seed = |id: &str, mime: &str, bytes: Vec<u8>, width: u32, height: u32| {
        let asset = ImageAsset { mime: mime.into(), data: base64_codec::base64_standard_encode(bytes), width, height };
        let handle = image_asset_child_handle(id, &asset);
        scene.durable_artifacts.cold_insert(handle.child_id.clone(), durable_remodeling_asset(&asset).expect("durable"));
        scene.assets.cold_insert(id.into(), handle);
    };
    for (id, shift) in [("first", 0u32), ("second", 97)] {
        let pixels: Vec<u8> = (0..2_048u32 * 1_536).flat_map(|at| {
            let grain = (at.wrapping_add(shift).wrapping_mul(2_654_435_761) >> 16) % (noise + 1);
            let base = (at % 2_048 + at / 2_048) / 16 + grain;
            [base.min(255) as u8, (base / 2 + shift).min(255) as u8, (255 - base.min(255)) as u8, 255]
        }).collect();
        seed(id, "image/png", semio_framework_pixels::encode_png(&semio_framework_pixels::RasterImage { width: 2_048, height: 1_536, pixels }).expect("png"), 2_048, 1_536);
    }
    let mut pairs = MatchPairsBuilder::default();
    let rows: Vec<[f32; 4]> = (0..200).map(|at| [at as f32 * 10.0, at as f32 * 7.0, at as f32 * 10.0 + 4.0, at as f32 * 7.0 + 2.0]).collect();
    assert!(pairs.push(0, 1, &rows, [2_048, 1_536], [2_048, 1_536], &["photos".to_string()]));
    seed(MATCH_PAIRS_ASSET_ID, INSPECTION_MIME, pairs.finish().expect("pairs").into_bytes(), 0, 0);
    scene.streams.push(MediaStream { id: "photos".into(), frames: ["first", "second"].iter().enumerate().map(|(index, id)| FrameRef { index: index as u32, asset_id: (*id).into(), ..Default::default() }).collect(), ..Default::default() });
    scene.results.sparse = Some(SparseCloud { points: Float32Buffer::from_f32_slice(&[0.0, 0.0, 1.0]), colors: None });
    scene
}

/// ⚖️ The match view and its zoom take at most a quarter of what one surface may hold with pictures like photographs,
/// and still fit one publication with pictures of pure noise.
#[test]
fn the_match_view_stays_inside_the_surface_limits() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let limits = semio_ui_runtime::SurfaceReconcileLimits::default();
    for (noise, share) in [(12, 4), (255, 1)] {
        let scene = scene_of_a_pair(noise);
        for match_number in [0, 1] {
            let chosen = RemodelingTransient { frame_picture: "matches".into(), match_number, ..Default::default() };
            let shown = inspection(&scene, &RemodelingFrameCursor::default(), &chosen, Locale::En).expect("controls").expect("inspection");
            let surface = shown.surface.unwrap_or_else(|| panic!("noise {noise}, match {match_number}: no surface fits"));
            let text = semio_plugin::artifact_app_laws::built_carrier_text(&surface).len();
            let (_, items) = semio_ui_runtime::surface_subtree_cost(&semio_plugin::built_to_component_tree(surface).root).expect("the census prices the tree");
            assert!(items < limits.max_items / share && text < limits.max_bytes / share, "noise {noise}, match {match_number}: {items} items, {text} bytes");
        }
    }
}
