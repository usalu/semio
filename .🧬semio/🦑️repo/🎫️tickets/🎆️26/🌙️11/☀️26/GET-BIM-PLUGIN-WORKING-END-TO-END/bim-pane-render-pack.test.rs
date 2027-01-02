use super::*;

fn fixture(window: &str) -> PaneRenderOutcome {
    let lifetime = ActorInstanceLifetime { activation_generation: u64::MAX, instance_id: 3, guest_lifetime: 7 };
    PaneRenderOutcome::Unchanged(PaneRenderReceipt {
        request: PaneRefreshRequest {
            lifetime, transition_sequence: 3, pane_epoch: 3, refresh_id: 9,
            window_id: window.to_owned(), window_kind_id: "plan".to_owned(),
        },
        surface: PaneRenderSurface { instance: 3, surface: window.to_owned() },
        revision: 8,
        patch_receipt: ActorUiPatchReceipt { lifetime, patch_sequence: u64::MAX },
    })
}

#[semio_framework_async_macros::async_test]
async fn pane_render_pack_preserves_boundary_widths_and_does_not_read_the_following_field() {
    for length in [1, 127, 128, 512] {
        let expected = fixture(&"p".repeat(length));
        let mut bytes = Vec::new();
        pack_pane_render_outcome(Some(&expected), &mut bytes).await.unwrap();
        assert_eq!(bytes[0], 4);
        assert_eq!(&bytes[1..9], &u64::MAX.to_le_bytes());
        assert_eq!(&bytes[45..47], &(length as u16).to_le_bytes());
        let next = bytes.len();
        bytes.extend_from_slice(&17u64.to_le_bytes());
        let mut cursor = 0;
        assert_eq!(unpack_pane_render_outcome(&bytes, &mut cursor).await.unwrap(), Some(expected));
        assert_eq!(cursor, next);
        assert_eq!(pack::read_u64(&bytes, &mut cursor, "following field").await.unwrap(), 17);
        for prefix in [0, 1, 47, next - 1] {
            let mut cursor = 0;
            assert!(unpack_pane_render_outcome(&bytes[..prefix], &mut cursor).await.is_err());
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn pane_render_pack_rejects_oversized_and_foreign_receipts_without_publishing() {
    let invalid = fixture(&"p".repeat(513));
    let mut bytes = vec![40];
    assert!(pack_pane_render_outcome(Some(&invalid), &mut bytes).await.is_err());
    assert_eq!(bytes, vec![40]);
    let mut foreign = fixture("plan");
    if let PaneRenderOutcome::Unchanged(receipt) = &mut foreign {
        receipt.patch_receipt.lifetime.guest_lifetime = 6;
    }
    assert!(pack_pane_render_outcome(Some(&foreign), &mut bytes).await.is_err());
    assert_eq!(bytes, vec![40]);
    bytes.clear();
    pack_pane_render_outcome(Some(&fixture("plan")), &mut bytes).await.unwrap();
    bytes[45..47].copy_from_slice(&513u16.to_le_bytes());
    assert!(unpack_pane_render_outcome(&bytes, &mut 0).await.is_err());
    bytes[0] = 5;
    assert!(matches!(unpack_pane_render_outcome(&bytes, &mut 0).await, Err(pack::PackError::InvalidTag { .. })));
}
