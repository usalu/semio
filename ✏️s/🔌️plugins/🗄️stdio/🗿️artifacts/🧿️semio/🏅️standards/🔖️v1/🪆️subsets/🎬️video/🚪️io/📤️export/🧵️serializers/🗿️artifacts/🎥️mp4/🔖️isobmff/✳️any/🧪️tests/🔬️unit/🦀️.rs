use super::*;
use semio_s_artifact_stdio_semio_video_import::deserializers::artifacts::mp4::v_isobmff::any::SemioVideoFromMp4;
use semio_s_artifact_stdio_semio_video_model::schema::snapshot::SemioRational;
use semio_s_artifact_stdio_semio_video_model::schema::snapshot::SemioVideoSample;
use semio_s_artifact_stdio_semio_video_model::schema::snapshot::SemioVideoStream;
use semio_s_artifact_stdio_semio_video_model::schema::snapshot::SemioVideoStreamKind;
use semio_s_artifact_stdio_semio_video_model::schema::snapshot::STDIO_SEMIOVIDEO_DOCUMENT_SCHEMA;
use semio_plugin::ArtifactDeserializer;

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn real_world_video() -> SemioVideoSnapshot {
    SemioVideoSnapshot {
        schema: STDIO_SEMIOVIDEO_DOCUMENT_SCHEMA.into(),
        streams: vec![SemioVideoStream {
            kind: SemioVideoStreamKind::Video,
            codec: "avc1".into(),
            width: 640,
            height: 480,
            rate: SemioRational { num: 30, den: 1 },
            samples: vec![SemioVideoSample { pts: 0, key: true, data: vec![1, 2, 3] }, SemioVideoSample { pts: 1, key: false, data: vec![4, 5] }, SemioVideoSample { pts: 2, key: false, data: vec![6] }],
        }],
    }
}

/// 🧪️ codec_retention_law-style round trip FROM the semio side: video -> mp4 -> video must be
/// a clean fixpoint (everything `video` can represent survives), even though mp4 -> video ->
/// mp4 is documented-lossy (sps/pps/cts_offset) and therefore not the direction under test.
#[semio_framework_async_macros::async_test]
async fn video_to_mp4_to_video_round_trips_everything_the_video_subset_can_represent() {
    let original = real_world_video();
    let mp4 = ::semio_framework_async::poll::resolve_ready(SemioVideoToMp4::serialize(&original)).expect("serialize");
    assert_eq!(mp4.tracks.len(), 1);
    assert_eq!(mp4.tracks[0].timescale, 30);
    assert_eq!(mp4.tracks[0].width, 640);
    assert_eq!(mp4.tracks[0].height, 480);
    let back = ::semio_framework_async::poll::resolve_ready(SemioVideoFromMp4::deserialize(&mp4)).expect("deserialize");
    assert_eq!(back, original);
}

#[semio_framework_async_macros::async_test]
async fn codec_name_longer_than_four_bytes_is_truncated_not_panicking() {
    let mut snap = real_world_video();
    snap.streams[0].codec = "hevc-main10".into();
    let mp4 = ::semio_framework_async::poll::resolve_ready(SemioVideoToMp4::serialize(&snap)).expect("serialize");
    assert_eq!(mp4.tracks[0].codec.nal_length_size, 4);
}

#[semio_framework_async_macros::async_test]
async fn empty_stream_list_serializes_to_zero_tracks() {
    let snap = SemioVideoSnapshot { schema: STDIO_SEMIOVIDEO_DOCUMENT_SCHEMA.into(), streams: Vec::new() };
    let mp4 = ::semio_framework_async::poll::resolve_ready(SemioVideoToMp4::serialize(&snap)).expect("serialize");
    assert!(mp4.tracks.is_empty());
}

/// 🔮️ The `mp4` crate reads the exported bytes and yields each sample unchanged.
#[semio_framework_async_macros::async_test]
async fn mp4_bytes_are_read_by_the_third_party_mp4_crate() {
    let mut video = real_world_video();
    video.streams[0].codec = "jpeg".into();
    let snapshot = ::semio_framework_async::poll::resolve_ready(SemioVideoToMp4::serialize(&video)).expect("serialize");
    let bytes = semio_s_artifact_stdio_mp4::standards::isobmff::subsets::any::io::encode_mp4(&snapshot);
    let size = bytes.len() as u64;
    let mut reader = mp4::Mp4Reader::read_header(std::io::Cursor::new(bytes), size).expect("mp4");
    assert_eq!(reader.tracks().len(), 1);
    assert_eq!(reader.sample_count(1).expect("count"), 3);
    for (index, expected) in video.streams[0].samples.iter().enumerate() {
        let sample = reader.read_sample(1, index as u32 + 1).expect("read").expect("sample");
        assert_eq!(sample.bytes.to_vec(), expected.data);
    }
}
