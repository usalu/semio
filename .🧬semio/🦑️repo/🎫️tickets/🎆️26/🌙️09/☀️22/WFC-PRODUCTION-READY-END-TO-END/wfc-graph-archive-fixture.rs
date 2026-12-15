use std::{env, fs, future::Future, pin::pin, task::{Context, Poll, Waker}};
use semio_s_artifact_wfc_2d_schema::{schema::snapshot::{Wfc2dSlot, Wfc2dSnapshot, Wfc2dTile}, standards::v1::subsets::any::io::binary::snapshot as binary2};
use semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::io::{binary::snapshot as binary3, text::snapshot as text3};

fn ready<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut cx = Context::from_waker(Waker::noop());
    loop { match future.as_mut().poll(&mut cx) { Poll::Ready(value) => return value, Poll::Pending => std::thread::yield_now() } }
}

fn archive(pack: Vec<u8>, schema: &str, kind: &str, id: &str) -> Vec<u8> {
    let log = semio_os_spr::HistoryLog { doc_id: id.into(), schema: schema.into(), composition: Some(semio_os_spr::HistoryComposition { owner: None, dialect: Some((kind.into(), "1".into(), "*".into())) }), ..Default::default() };
    let parent_spr = ready(semio_os_spr::encode_history(&log, &semio_os_spr::EncodeOptions::default())).expect("encode history");
    let archive = semio_os_spr::DocumentArchivePack { parent_pack: pack, parent_spr, members: vec![] };
    let bytes = semio_os_spr::encode_document_archive_bytes(&archive).expect("encode archive");
    let decoded = ready(semio_os_spr::decode_document_archive_bytes(&bytes)).expect("decode archive");
    assert_eq!(decoded, archive);
    let history = ready(semio_os_spr::decode_history(&decoded.parent_spr, &semio_os_spr::DecodeOptions::default())).expect("decode history");
    assert_eq!(history.schema, schema);
    assert_eq!(history.doc_id, id);
    assert_eq!(history.composition, log.composition);
    assert!(history.edits.is_empty());
    bytes
}

/// 🔎️ Read the actual folder archive through the same Pack and SPR decoders as the graph fixture.
fn inspect_reconnect(path: &str) {
    let bytes = fs::read(path).expect("read folder archive");
    let archive = ready(semio_os_spr::decode_document_archive_bytes(&bytes)).expect("decode folder archive");
    let history = ready(semio_os_spr::decode_history(&archive.parent_spr, &semio_os_spr::DecodeOptions::default())).expect("decode folder history");
    let (slots, seed) = match history.doc_id.as_str() {
        "22222222-2222-4222-8222-222222222222" => {
            let snapshot = binary2::decode(&archive.parent_pack).expect("decode 2D folder snapshot");
            (snapshot.slots.len(), snapshot.seed)
        }
        "33333333-3333-4333-8333-333333333333" => {
            let snapshot = binary3::decode(&archive.parent_pack).expect("decode 3D folder snapshot");
            (snapshot.slots.len(), snapshot.seed)
        }
        other => panic!("unexpected fixture document {other}"),
    };
    let verbs: Vec<_> = history.edits.iter().map(|edit| (edit.verb.as_deref(), edit.ops.len())).collect();
    println!("document={} schema={} slots={slots} baseline_seed={seed} members={} authored={verbs:?}", history.doc_id, history.schema, archive.members.len());
    assert_eq!(slots, 256);
    assert_eq!(verbs.len(), 3);
    assert!(verbs.iter().all(|(_, operations)| *operations == 1));
}

fn main() {
    let args: Vec<String> = env::args().collect();
    assert_eq!(args.len(), 3, "usage: helper INPUT.wfc3d OUTPUT_DIRECTORY or helper --inspect-reconnect ARCHIVE");
    if args[1] == "--inspect-reconnect" {
        inspect_reconnect(&args[2]);
        return;
    }
    let mut two = Wfc2dSnapshot::default();
    two.seed = 7;
    two.tiles = (0..2).map(|i| Wfc2dTile { id: format!("tile-{i}"), weight: 1.0, ..Default::default() }).collect();
    two.slots = (0..256).map(|i| Wfc2dSlot { id: format!("slot-{i}"), x: (i % 16) as f64, y: (i / 16) as f64, width: 1.0, height: 1.0, ..Default::default() }).collect();
    let pack2 = binary2::encode(&two);
    assert_eq!(binary2::decode(&pack2).expect("decode 2d"), two);
    let mut three = text3::parse_dsl(&fs::read_to_string(&args[1]).expect("read DSL")).expect("parse DSL");
    assert_eq!(three.slots.len(), 256);
    three.seed = 7;
    let pack3 = binary3::encode(&three);
    assert_eq!(binary3::decode(&pack3).expect("decode 3d"), three);
    fs::create_dir_all(&args[2]).expect("create output");
    fs::write(format!("{}/wfc2d-256.semio-archive", args[2]), archive(pack2, &two.schema, "s.wfc.wfc2d", "22222222-2222-4222-8222-222222222222")).expect("write 2d");
    fs::write(format!("{}/wfc3d-256.semio-archive", args[2]), archive(pack3, &three.schema, "s.wfc.wfc3d", "33333333-3333-4333-8333-333333333333")).expect("write 3d");
}
