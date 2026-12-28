mod opaque_scene_retirement_tests {
    use super::*;

    #[test]
    fn fixed_quarantine_saturates_before_scene_ownership_transfer() {
        let mut registry = OpaqueSceneRetirementRegistry::default();
        for _ in 0..OPAQUE_SCENE_RETIREMENT_CAPACITY {
            let token = registry.reserve().expect("fixed quarantine credit");
            registry.publish(token, Scene::new());
        }
        assert!(registry.reserve().is_none());
        assert!(registry.faulted);
        assert_eq!(registry.active(), OPAQUE_SCENE_RETIREMENT_CAPACITY);
    }

    #[test]
    fn late_opaque_scene_token_is_rejected_before_owner_publication() {
        let mut registry = OpaqueSceneRetirementRegistry::default();
        let token = registry.reserve().expect("fixed quarantine credit");
        registry.publish(token, Scene::new());
        assert!(registry.token_is_current(token));
        assert_eq!(registry.advance(token, 1, 1), OpaqueSceneRetirementStep::Complete { released_items: 1, credited_bytes: 0, released_bytes: 0 });
        assert!(!registry.token_is_current(token));
        assert_eq!(registry.advance(token, 1, 1), OpaqueSceneRetirementStep::Fault);
    }

    #[test]
    fn terminal_opaque_scene_slots_are_reused_after_exact_cursor_drain() {
        let mut registry = OpaqueSceneRetirementRegistry::default();
        for _ in 0..=OPAQUE_SCENE_RETIREMENT_CAPACITY {
            let token = registry.reserve().expect("terminal opaque scene slot is reusable");
            let mut scene = Scene::new();
            scene.pop_layer();
            registry.publish(token, scene);
            assert_eq!(registry.advance(token, 1, usize::MAX), OpaqueSceneRetirementStep::Pending { released_items: 0, credited_bytes: 0, released_bytes: 0 });
            assert_eq!(registry.advance(token, 1, usize::MAX), OpaqueSceneRetirementStep::Pending { released_items: 1, credited_bytes: 0, released_bytes: 0 });
            assert!(matches!(registry.advance(token, 1, usize::MAX), OpaqueSceneRetirementStep::Complete { released_items: 1, .. }));
            assert_eq!(registry.active(), 0);
        }
        assert!(!registry.faulted);
    }
}

/// 🧱️ The `boxed_fixed_slots` law for this module's fixed slot tables, against the one committed
/// budget every implementation of it reads (`the committed fixed-slot fixture`).
///
/// Asserts the measured shape of each table (capacity, one slot's bytes, the owner's own bytes)
/// against that record, that each owner is smaller than the table it owns — the structural proof the
/// slots are heap-first rather than an inline `[T; N]` field — and then constructs them on a thread
/// holding only the fixture's `boundedThreadStackBytes`. `Builder::stack_size` overrides
/// `RUST_MIN_STACK`, so the repo runner's 128 MiB floor cannot hide a re-inflated frame here.
#[test]
#[cfg(not(target_arch = "wasm32"))]
fn opaque_scene_retirement_slot_table_is_heap_first_and_fits_a_bounded_thread_stack() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🧱️boxed-fixed-slots/🔣️.json")).expect("🧱️ the committed fixed-slot-table budget parses");
    let declared: Vec<semio_framework_async_slots::FixedSlotTableBudget> = fixture["tables"]
        .as_array()
        .expect("🧱️ the budget lists its tables")
        .iter()
        .filter(|table| table["guard"] == "canvas")
        .map(|table| semio_framework_async_slots::FixedSlotTableBudget::new(table["owner"].as_str().expect("owner"), table["capacity"].as_u64().expect("capacity") as usize, table["elementSizeBytes"].as_u64().expect("element bytes") as usize, table["ownerSizeBytes"].as_u64().expect("owner bytes") as usize))
        .collect();
    let measured = vec![
        semio_framework_async_slots::FixedSlotTableBudget::new("renderer::OpaqueSceneRetirementRegistry", OPAQUE_SCENE_RETIREMENT_CAPACITY, size_of::<OpaqueSceneRetirementSlot>(), size_of::<OpaqueSceneRetirementRegistry>()),
    ];
    semio_framework_async_slots::assert_fixed_slot_tables(
        "canvas",
        fixture["boundedThreadStackBytes"].as_u64().expect("bounded stack budget") as usize,
        fixture["conversionThresholdBytes"].as_u64().expect("conversion threshold") as usize,
        &declared,
        &measured,
        || {
            drop(OpaqueSceneRetirementRegistry::default());
        },
    );
}

/// 🪪️ One picture keeps one rasterizer identity across frames and clones; another picture gets its own.
#[cfg(test)]
#[test]
fn an_image_keeps_its_identity_until_it_is_another_picture() {
    let pixels = SharedArc::new(vec![0u8; 16]);
    let image = RasterImage::rgba8(2, 2, SharedArc::clone(&pixels));
    let drawn = image.to_peniko().data.id();
    assert_eq!(image.to_peniko().data.id(), drawn, "the next frame uploads nothing");
    assert_eq!(image.clone().to_peniko().data.id(), drawn);
    assert_eq!(image.clone_data().to_peniko().data.id(), drawn);
    let next = RasterImage::rgba8(2, 2, pixels);
    assert_ne!(next.to_peniko().data.id(), drawn, "a new picture is uploaded even where its bytes look alike");
    assert_eq!(next, image);
}


/// 🖼️ Retained images remain ordinary CPU draws while transforms preserve the marker.
#[test]
#[cfg(not(all(target_arch = "wasm32", target_env = "p2")))]
fn retained_image_survives_scene_append_and_keeps_other_images_ordinary() {
    let image = RasterImage::rgba8(2, 2, SharedArc::new(vec![37; 16]));
    let mut source = Scene::new();
    source.draw_retained_image(image.clone_data(), Affine::IDENTITY);
    source.draw_image(&image, Affine::IDENTITY);
    let mut copy = Scene::new();
    copy.append(&source, Some(Affine::IDENTITY));
    assert!(matches!(&copy.0[0], SceneCommand::DrawImage { retained: true, .. }));
    assert!(matches!(&copy.0[1], SceneCommand::DrawImage { retained: false, .. }));
    assert_eq!(copy.retained_image().unwrap(), &image);
    assert_eq!(copy.command_len(), source.command_len());
}
