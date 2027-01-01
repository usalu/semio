//! 🧪️ Exercises the chooser's original private transaction and all-or-nothing publication.
use super::*;
use semio_plugin::artifact_app_laws::OriginalWorkFixture;

const FILE: &[u8] = include_bytes!("../../../../../../../../../../../../🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/mounted-editable-synthetic.psd");

#[test]
fn original_photoshop_transaction_refuses_early_output_and_seals_one_edit() {
    let mut caller = OriginalWorkFixture::new();
    let grant = OriginalWorkFixture::stock();
    let mut file = Some(FILE.to_vec());
    let mut transaction = PsdFileTransaction::default();
    let mut published = None;
    for _ in 0..8192 {
        let state = caller.work_turn(grant, 4096, |cx| transaction.advance(&mut file, cx)).unwrap();
        match state {
            PsdFileTransactionStep::Prepared(width, height) => {
                assert!(file.is_none());
                assert!(published.is_none());
                assert!(caller.work_turn(grant, 4096, |cx| transaction.begin(RasterCanvas::centered(width, height), 0, 2, None, cx)).is_err());
                assert!(caller.work_turn(grant, 4096, |cx| transaction.begin(RasterCanvas::centered(width, height), 0, 3, None, cx)).unwrap());
            }
            PsdFileTransactionStep::Complete => {
                assert!(file.is_none());
                assert!(!caller.work_turn(grant, 0, |cx| transaction.transfer_mutations(&mut published, cx)).unwrap());
                assert!(published.is_none());
                assert!(caller.work_turn(grant, 32, |cx| transaction.transfer_mutations(&mut published, cx)).unwrap());
                break;
            }
            PsdFileTransactionStep::Pending => assert!(published.is_none()),
            PsdFileTransactionStep::Bitmap => panic!("a layered PSD must not enter the bitmap path"),
        }
    }
    let rows = published.unwrap();
    assert_eq!(rows.len(), 6);
    assert!(rows[..3].iter().all(|row| matches!(row, RasterMutation::AddLayerAsset(_))));
    assert!(rows[3..].iter().all(|row| matches!(row, RasterMutation::CreateLayer(_))));
    transaction.cancel();
    for _ in 0..64 {
        if transaction.terminal_is_empty() { break }
        caller.turn(grant, |cx| cx.with_original_retirement(|cx| transaction.close_step(cx))).unwrap();
    }
    assert!(transaction.terminal_is_empty());
    assert_eq!(rows.len(), 6);
    let mut empty = semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot();
    empty.canvas = RasterCanvas::centered(2, 1);
    let mut draft = super::super::PsdFileSnapshotWork::new(empty, rows);
    use semio_framework_job::{default_now_us, OriginalRetirementPump};
    for _ in 0..8192 {
        if draft.is_ready() { break; }
        let mut turn = OriginalRetirementPump::new().turn(4096, u64::MAX, default_now_us, grant).unwrap();
        turn.with_effect(|effect| draft.advance(4096, effect)).unwrap().unwrap().0.unwrap();
    }
    assert!(draft.is_ready());
    let mut turn = OriginalRetirementPump::new().turn(4096, u64::MAX, default_now_us, grant).unwrap();
    let (snapshot, _) = turn.with_effect(|effect| draft.take_result(effect)).unwrap().unwrap().0.unwrap().unwrap();
    assert!(draft.terminal_is_empty());
    assert_eq!(snapshot.assets.len(), 3);
    assert_eq!(snapshot.layers.len(), 2);
    let layer = snapshot.layers.iter().find_map(|layer| match layer {
        semio_s_artifact_raster_raster_model::RasterLayerNode::Group { children, .. } => children.first(),
        _ => None,
    }).unwrap();
    let semio_s_artifact_raster_raster_model::RasterLayerNode::Pixel { mask: Some(mask), .. } = layer
    else { panic!("opened Photoshop group requires its editable mask"); };
    let key = mask.image_key.as_ref().unwrap();
    let mask = semio_s_artifact_raster_raster_model::raster_asset_image_ref(snapshot.assets.get(key).unwrap()).unwrap();
    assert_eq!(mask.frames[0].rgba8, [255, 255, 255, 255, 0, 0, 0, 255]);
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(snapshot);
}
