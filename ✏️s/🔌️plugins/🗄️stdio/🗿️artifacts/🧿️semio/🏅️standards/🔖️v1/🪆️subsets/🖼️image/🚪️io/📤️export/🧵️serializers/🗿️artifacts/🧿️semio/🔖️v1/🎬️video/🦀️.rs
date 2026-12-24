//! 🎞️ `s.stdio.semio/v1/image` → `video`: every frame becomes one png key frame of one video stream.

use crate::serializers::artifacts::semio::v1::document::frame_png;
use semio_framework_diagnostic::notice::{Notice, Noticed};
use semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot;
use semio_s_artifact_stdio_semio_video_model::schema::snapshot::{SemioRational, SemioVideoSample, SemioVideoSnapshot, SemioVideoStream, SemioVideoStreamKind, STDIO_SEMIOVIDEO_DOCUMENT_SCHEMA};

/// ⏱️ Shown time of a frame whose source states none.
pub const DEFAULT_FRAME_DELAY_MS: u32 = 1000;

/// 🎬️ The frames of `image` as a png stream timed in milliseconds.
pub fn image_to_video(image: &SemioImageSnapshot) -> Result<Noticed<SemioVideoSnapshot>, String> {
    let mut notices = Vec::new();
    let mut samples = Vec::with_capacity(image.frames.len());
    let mut pts = 0u64;
    for (index, frame) in image.frames.iter().enumerate() {
        samples.push(SemioVideoSample { pts, key: true, data: frame_png(image, index)? });
        pts += u64::from(if frame.delay_ms == 0 { DEFAULT_FRAME_DELAY_MS } else { frame.delay_ms });
    }
    if samples.is_empty() {
        return Err("the image has no frame | das Bild hat kein Einzelbild".into());
    }
    if image.frames.iter().any(|frame| frame.delay_ms == 0) {
        notices.push(Notice::new("convert.frameDelayAssumed", &[("milliseconds", DEFAULT_FRAME_DELAY_MS.to_string())], "frames without a delay are shown for one second", "Einzelbilder ohne Verzögerung werden eine Sekunde gezeigt"));
    }
    if image.icc.is_some() || !image.metadata.is_empty() {
        notices.push(Notice::new("convert.metadataDropped", &[], "colour profile and metadata are left out", "Farbprofil und Metadaten werden weggelassen"));
    }
    let stream = SemioVideoStream { kind: SemioVideoStreamKind::Video, codec: "png".into(), width: image.width, height: image.height, rate: SemioRational { num: 1000, den: 1 }, samples };
    Ok(Noticed { value: SemioVideoSnapshot { schema: STDIO_SEMIOVIDEO_DOCUMENT_SCHEMA.into(), streams: vec![stream] }, notices })
}
