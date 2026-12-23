use super::*;

#[semio_framework_async_macros::async_test]
async fn definition_declares_the_paint2d_surface_and_body_key() {
    let definition = definition();
    assert_eq!(definition.body_key, RASTER_PLAY_BODY_COMPOSITE);
    assert!(matches!(definition.surface_kind, SurfaceKind::Paint2d));
    assert!(definition.options.measures.is_empty(), "measures are config-derived per frame, never frozen into the manifest");
}

#[semio_framework_async_macros::async_test]
async fn selection_merge_is_an_exact_window_option() {
    let measures = window_measures("intersect", &crate::terminology::RasterPlayLabels::NATIVE_EN);
    let [WindowMeasure::Select { value, items, on_change, .. }] = measures.as_slice() else { panic!("selection options") };
    assert_eq!(value, "intersect");
    assert_eq!(on_change.action, "setSelectionMerge");
    assert_eq!(items.iter().map(|item| item.value.as_str()).collect::<Vec<_>>(), ["replace", "add", "subtract", "intersect"]);
}

fn noise_document(images: u32, side: u32) -> RasterDocument {
    let mut document = semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_document();
    for index in 0..images {
        let mut state = 0x9e37_79b9_u32.wrapping_add(index);
        let pixels = (0..side * side * 4).map(|_| {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            (state >> 24) as u8
        }).collect();
        let image = std::sync::Arc::new(semio_s_artifact_raster_raster_model::semio_image_from_rgba8(side, side, pixels));
        let id = format!("layer-{index}");
        let handle = semio_s_artifact_raster_raster_model::image_content_child_handle(&id, &image).with_local_owner(image);
        assert!(document.assets.insert(id, handle).is_ok());
    }
    document
}

fn carried(node: &BuiltNode, out: &mut String) {
    if let semio_ui_contract::Component::Text(text) = &node.component { out.push_str(&text.packed_payload()); }
    for child in node.children.iter() { carried(child, out); }
}

fn carrier(surface: &BuiltNode, key: &str) -> String {
    let mut text = String::new();
    if let Some(node) = surface.children.iter().find(|node| node.key.as_str() == key) { carried(node, &mut text); }
    text
}

fn assert_arrives(surface: BuiltNode, what: &str) {
    let usage = semio_ui_runtime::surface_subtree_usage(&semio_plugin::built_to_component_tree(surface).root).unwrap_or_else(|fault| panic!("{what}: {fault:?}"));
    assert!(usage.fits(semio_ui_runtime::SurfaceReconcileLimits::default()), "{what}: {usage:?}");
}

/// 📦️ The composite window of a document holding 64 KiB, 1, 2, 4 and 20 MiB of image data, and 0.5 and 0.8 MB of inline
/// image text on both sides of the calculated edge of one surface: a receiver that asks for no
/// content gets the image inline while it fits and the notice in its language otherwise; a receiver that asks for content
/// gets a surface the reconciler admits and every image byte over as many publications as it takes.
#[test]
fn a_large_image_arrives_by_content_and_is_never_refused_silently_inline() {
    use semio_plugin::{Locale, TreeWindowRequest, WindowResourceRequests};
    use semio_ui_contract::window_resource::{WindowResource, WindowResourcePage, WINDOW_RESOURCE_CONTENT_BODY_KEY, WINDOW_RESOURCE_PAGE_BYTES, WINDOW_RESOURCE_SCENE_SUPPORT_KEY};
    const LANE: &str = "framework.scene.paint2d.assets";
    let body = RASTER_PLAY_BODY_COMPOSITE;
    let config = RasterConfig::default();
    for (window, images, side, fits_inline) in [("content-64k", 1, 128, true), ("content-half-mb-text", 1, 306, true), ("content-four-fifth-mb-text", 1, 387, false), ("content-1m", 1, 512, false), ("content-2m", 1, 724, false), ("content-4m", 1, 1024, false), ("content-20m", 5, 1024, false)] {
        let document = noise_document(images, side);
        let publish = |locale: Locale, requests: Option<&WindowResourceRequests<'_>>| render(&document, &config, None, "selectLayers", "replace", &[], None, None, locale, requests).unwrap();
        let inline: serde_json::Value = serde_json::from_str(&semio_s_artifact_raster_raster_editor_session::assets_json_from_document(&document)).unwrap();
        let text = inline["layer-0"]["data"].as_str().unwrap().len();
        if side == 306 { assert!((490_000..520_000).contains(&text), "{window}: {text}"); }
        if side == 387 { assert!((790_000..820_000).contains(&text), "{window}: {text}"); }
        for locale in [Locale::En, Locale::De] {
            let plain = publish(locale, None);
            if fits_inline {
                assert_eq!(serde_json::from_str::<serde_json::Value>(&carrier(&plain, LANE)).unwrap(), inline, "{window}");
            } else {
                let mut told = String::new();
                carried(&plain, &mut told);
                assert_eq!(told, semio_s_artifact_raster_raster_fault_notices::raster_surface_too_large(locale), "{window}");
            }
            assert_arrives(plain, window);
        }
        let support = TreeWindowRequest { body_key: body.into(), node_key: WINDOW_RESOURCE_SCENE_SUPPORT_KEY.into(), open: None, offset: 1, rows: 0 };
        let owner = WindowResource::owner_digest(window, &format!("{RASTER_PLAY_SURFACE_COMPOSITE}/{WINDOW_RESOURCE_CONTENT_BODY_KEY}"));
        let resource = |part: &str| {
            let (digest, bytes) = part.split_once('.').unwrap();
            WindowResource { owner, digest: u64::from_str_radix(digest, 16).unwrap(), bytes: bytes.parse().unwrap() }
        };
        let mut arrived = std::collections::BTreeMap::<String, String>::new();
        let mut wanted = Vec::<String>::new();
        let mut lane = serde_json::Value::Null;
        let mut publications = 0;
        loop {
            let mut requests = vec![support.clone()];
            for part in &wanted {
                let received = arrived.get(part).map_or(0, String::len);
                if received < resource(part).bytes as usize { requests.push(TreeWindowRequest { body_key: body.into(), node_key: resource(part).request_key(), open: None, offset: (received / WINDOW_RESOURCE_PAGE_BYTES) as u32 + 1, rows: 1 }); }
            }
            if publications > 0 && requests.len() == 1 { break; }
            let surface = publish(Locale::En, Some(&WindowResourceRequests { window_id: window, body_key: body, requests: &requests }));
            publications += 1;
            if publications == 1 {
                lane = serde_json::from_str(&carrier(&surface, LANE)).unwrap();
                wanted = lane.as_object().unwrap().values().filter_map(|entry| entry["content"].as_str()).flat_map(|reference| reference.split('+')).map(str::to_owned).collect();
                assert!(!wanted.is_empty() && carrier(&surface, LANE).len() < 512 * images as usize, "{window}");
            }
            let frames = carrier(&surface, WINDOW_RESOURCE_CONTENT_BODY_KEY);
            let before: usize = arrived.values().map(String::len).sum();
            let mut rest = frames.as_str();
            while let Some((header, after)) = rest.split_once('\n') {
                let (key, length) = header.split_once(' ').unwrap();
                let page = WindowResourcePage::parse(key).unwrap().resource;
                let (text, next) = after.split_at(length.parse().unwrap());
                arrived.entry(format!("{:016x}.{}", page.digest, page.bytes)).or_default().push_str(text);
                rest = next;
            }
            assert!(arrived.values().map(String::len).sum::<usize>() > before, "{window}: publication {publications} brought nothing");
            assert_arrives(surface, window);
        }
        for (asset_id, entry) in lane.as_object().unwrap() {
            let Some(reference) = entry["content"].as_str() else { continue };
            let text: String = reference.split('+').map(|part| arrived[part].as_str()).collect();
            assert_eq!(serde_json::from_str::<serde_json::Value>(&text).unwrap(), inline[asset_id]["data"], "{window}");
        }
        println!("{window}: {} image bytes in {publications} publications", arrived.values().map(String::len).sum::<usize>());
        semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(document);
    }
}
