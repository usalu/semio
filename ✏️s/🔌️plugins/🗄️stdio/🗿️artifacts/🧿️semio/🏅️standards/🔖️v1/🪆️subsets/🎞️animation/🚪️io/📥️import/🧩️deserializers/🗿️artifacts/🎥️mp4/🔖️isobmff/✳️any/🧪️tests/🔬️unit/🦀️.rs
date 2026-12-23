use super::*;
use semio_s_artifact_stdio_mp4::standards::isobmff::subsets::any::schema::snapshot::{Mp4Codec, Mp4Ftyp, Mp4Sample, Mp4Track};

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn real_world_mp4() -> Mp4Snapshot {
    Mp4Snapshot {
        schema: "stdio.mp4".into(),
        ftyp: Mp4Ftyp { major_brand: "isom".into(), minor_version: 0, compatible_brands: vec![] },
        movie: Default::default(),
        tracks: vec![Mp4Track {
            track_id: 1,
            timescale: 30,
            codec: Mp4Codec::default(),
            width: 640,
            height: 480,
            metadata: Default::default(),
            chunk_sample_counts: vec![2],
            samples: vec![Mp4Sample { data: vec![1], duration: 30, cts_offset: 0, sync: true }, Mp4Sample { data: vec![2], duration: 30, cts_offset: 0, sync: false }],
        }],
    }
}

#[semio_framework_async_macros::async_test]
async fn deserialize_exposes_real_sample_timing_as_a_step_scalar_channel() {
    let anim = ::semio_framework_async::poll::resolve_ready(SemioAnimationFromMp4::deserialize(&real_world_mp4())).expect("deserialize");
    assert_eq!(anim.timelines.len(), 1);
    assert_eq!(anim.timelines[0].name.as_deref(), Some("track-1"));
    let ch = &anim.timelines[0].channels[0];
    assert_eq!(ch.target.node, "track-1");
    assert_eq!(ch.interpolation, AnimInterpolation::Step);
    assert_eq!(ch.keyframes.len(), 2);
    assert_eq!(ch.keyframes[0].t, 0.0);
    assert_eq!(ch.keyframes[1].t, 1.0);
    assert_eq!(ch.keyframes[0].value, AnimValue::Scalar { value: 0.0 });
    assert_eq!(ch.keyframes[1].value, AnimValue::Scalar { value: 1.0 });
}

/// 🔮️ Sample durations written by the `mp4` crate become the keyframe times.
#[semio_framework_async_macros::async_test]
async fn mp4_written_by_the_third_party_mp4_crate_imports_its_timing() {
    let config = mp4::Mp4Config { major_brand: "isom".parse().expect("brand"), minor_version: 0, compatible_brands: Vec::new(), timescale: 1_000 };
    let mut writer = mp4::Mp4Writer::write_start(std::io::Cursor::new(Vec::new()), &config).expect("start");
    let media_conf = mp4::MediaConfig::AvcConfig(mp4::AvcConfig { width: 16, height: 16, seq_param_set: vec![0x67, 0x42, 0x00, 0x0A], pic_param_set: vec![0x68, 0xCE] });
    writer.add_track(&mp4::TrackConfig { track_type: mp4::TrackType::Video, timescale: 1_000, language: "und".into(), media_conf }).expect("track");
    for (start_time, duration) in [(0u64, 100u32), (100, 200)] {
        writer.write_sample(1, &mp4::Mp4Sample { start_time, duration, rendering_offset: 0, is_sync: true, bytes: vec![0, 0, 0, 1].into() }).expect("sample");
    }
    writer.write_end().expect("end");
    let snapshot = semio_s_artifact_stdio_mp4::standards::isobmff::subsets::any::io::decode_mp4(&writer.into_writer().into_inner()).expect("decode");
    let animation = ::semio_framework_async::poll::resolve_ready(SemioAnimationFromMp4::deserialize(&snapshot)).expect("deserialize");
    let times: Vec<f64> = animation.timelines[0].channels[0].keyframes.iter().map(|k| k.t).collect();
    assert_eq!(times, vec![0.0, 0.1]);
}
