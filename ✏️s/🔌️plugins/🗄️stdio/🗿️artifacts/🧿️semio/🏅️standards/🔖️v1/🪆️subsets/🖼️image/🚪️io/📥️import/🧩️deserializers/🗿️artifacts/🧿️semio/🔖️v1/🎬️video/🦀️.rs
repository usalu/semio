//! 📸️ `s.stdio.semio/v1/video` → `image`: the first sample of the first video stream as a still picture.
//! Only still codecs are decoded here (`png`, raw `rgba`, `jpeg` with the `jpg` feature); no inter-frame codec.

use semio_framework_diagnostic::notice::{Notice, Noticed};
use semio_s_artifact_stdio_semio_image::schema::snapshot::{SemioColorspace, SemioImageFrame, SemioImageSnapshot, STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_semio_video_model::schema::snapshot::{SemioVideoSnapshot, SemioVideoStreamKind};

fn decode(codec: &str, data: &[u8], width: u32, height: u32) -> Result<(u32, u32, Vec<u8>), String> {
    match codec.trim().to_ascii_lowercase().as_str() {
        "png" => {
            let png = semio_s_artifact_stdio_png::standards::v1_2::subsets::any::io::decode_png(data)?;
            let rgba8 = semio_s_artifact_stdio_png::schema::operations::png_rgba8_preview(&png.image)?;
            Ok((png.image.width, png.image.height, rgba8))
        }
        "rgba" if data.len() as u64 == u64::from(width) * u64::from(height) * 4 => Ok((width, height, data.to_vec())),
        #[cfg(feature = "jpg")]
        "jpeg" | "jpg" | "mjpg" | "mjpeg" => {
            let jpg = semio_s_artifact_stdio_jpg::standards::v_jfif_1_01::subsets::document::io::decode_jpg(data).map_err(|error| format!("{error:?}"))?;
            Ok((jpg.image.width, jpg.image.height, jpg.image.pixels))
        }
        other => Err(format!("the video codec {other:?} has no frame decoder | für den Videocodec {other:?} gibt es keinen Einzelbilddecoder")),
    }
}

/// 🎞️ The stated frame: sample 0 of the first video stream.
pub fn video_to_image(video: &SemioVideoSnapshot) -> Result<Noticed<SemioImageSnapshot>, String> {
    let stream = video.streams.iter().find(|stream| stream.kind == SemioVideoStreamKind::Video).ok_or("the video has no video stream | das Video hat keine Bildspur")?;
    let sample = stream.samples.first().ok_or("the video stream has no frame | die Bildspur hat kein Einzelbild")?;
    let (width, height, rgba8) = decode(&stream.codec, &sample.data, stream.width, stream.height)?;
    let mut notices = Vec::new();
    if stream.samples.len() > 1 {
        notices.push(Notice::new("convert.framesDropped", &[("count", (stream.samples.len() - 1).to_string())], "only the first video frame is kept", "nur das erste Videobild bleibt erhalten"));
    }
    if video.streams.len() > 1 {
        notices.push(Notice::new("convert.streamsDropped", &[("count", (video.streams.len() - 1).to_string())], "the other streams are left out", "die übrigen Spuren werden weggelassen"));
    }
    let value = SemioImageSnapshot { schema: STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA.into(), width, height, colorspace: SemioColorspace::Rgba, bit_depth: 8, frames: vec![SemioImageFrame { delay_ms: 0, rgba8 }], icc: None, metadata: Vec::new() };
    Ok(Noticed { value, notices })
}
