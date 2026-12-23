use super::*;
use semio_s_artifact_stdio_semio_video_import::deserializers::artifacts::avi::v1_0::any::SemioVideoFromAvi;
use semio_s_artifact_stdio_semio_video_model::schema::snapshot::SemioRational;
use semio_s_artifact_stdio_semio_video_model::schema::snapshot::SemioVideoSample;
use semio_s_artifact_stdio_semio_video_model::schema::snapshot::SemioVideoStream;
use semio_s_artifact_stdio_semio_video_model::schema::snapshot::STDIO_SEMIOVIDEO_DOCUMENT_SCHEMA;
use semio_plugin::ArtifactDeserializer;

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn real_world_video() -> SemioVideoSnapshot {
    SemioVideoSnapshot {
        schema: STDIO_SEMIOVIDEO_DOCUMENT_SCHEMA.into(),
        streams: vec![SemioVideoStream {
            kind: SemioVideoStreamKind::Video,
            codec: "MJPG".into(),
            width: 16,
            height: 16,
            rate: SemioRational { num: 10, den: 1 },
            samples: vec![SemioVideoSample { pts: 0, key: true, data: vec![1, 2, 3, 4] }, SemioVideoSample { pts: 1, key: false, data: vec![5, 6, 7, 8] }],
        }],
    }
}

#[semio_framework_async_macros::async_test]
async fn video_to_avi_to_video_round_trips_everything_the_video_subset_can_represent() {
    let original = real_world_video();
    let avi = ::semio_framework_async::poll::resolve_ready(SemioVideoToAvi::serialize(&original)).expect("serialize");
    assert_eq!(avi.streams.len(), 1);
    assert_eq!(avi.streams[0].strh.fcc_type, "vids");
    assert_eq!(avi.streams[0].strh.scale, 1);
    assert_eq!(avi.streams[0].strh.rate, 10);
    let back = ::semio_framework_async::poll::resolve_ready(SemioVideoFromAvi::deserialize(&avi)).expect("deserialize");
    assert_eq!(back, original);
}

#[semio_framework_async_macros::async_test]
async fn subtitle_kind_folds_to_auds_fcc_type_honestly_documented() {
    let mut snap = real_world_video();
    snap.streams[0].kind = SemioVideoStreamKind::Subtitle;
    let avi = ::semio_framework_async::poll::resolve_ready(SemioVideoToAvi::serialize(&snap)).expect("serialize");
    assert_eq!(avi.streams[0].strh.fcc_type, "auds");
}

/// 🔮️ The `riff` crate finds every frame chunk of the exported AVI unchanged.
#[semio_framework_async_macros::async_test]
async fn avi_bytes_are_read_by_the_third_party_riff_crate() {
    let video = real_world_video();
    let snapshot = ::semio_framework_async::poll::resolve_ready(SemioVideoToAvi::serialize(&video)).expect("serialize");
    let mut reader = std::io::Cursor::new(semio_s_artifact_stdio_avi::standards::v1_0::subsets::any::io::encode_avi(&snapshot));
    let root = riff::Chunk::read(&mut reader, 0).expect("riff");
    assert_eq!(root.read_type(&mut reader).expect("form").as_str(), "AVI ");
    let top: Vec<riff::Chunk> = root.iter(&mut reader).collect::<Result<_, _>>().expect("chunks");
    let movi = top.iter().find(|c| c.id().as_str() == "LIST" && c.read_type(&mut reader).expect("list").as_str() == "movi").expect("movi");
    let frames: Vec<riff::Chunk> = movi.iter(&mut reader).collect::<Result<_, _>>().expect("frames");
    let read: Vec<Vec<u8>> = frames.iter().filter(|c| c.id().as_str() == "00dc").map(|c| c.read_contents(&mut reader).expect("frame")).collect();
    assert_eq!(read, video.streams[0].samples.iter().map(|s| s.data.clone()).collect::<Vec<_>>());
}
