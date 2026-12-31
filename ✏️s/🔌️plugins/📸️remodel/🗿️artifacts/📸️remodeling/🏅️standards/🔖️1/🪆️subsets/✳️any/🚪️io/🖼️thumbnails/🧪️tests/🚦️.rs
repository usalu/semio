//! 🧪️ Thumbnail decoding and owned custody contracts.

use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::{verify_thumbnail_encoded, HashedThumbnail, ThumbnailAdmission, ThumbnailAdmissionError, ThumbnailAdmissionProgress, ThumbnailPixelAdmission, ThumbnailPixelJob, ThumbnailPngEnvelope, ThumbnailStaging, ThumbnailStagingInput};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{RemodelingContentDigest, ThumbnailBlob, THUMBNAIL_RECIPE};
use semio_s_artifact_stdio_jpg::standards::v_jfif_1_01::subsets::document::io as jpg;

#[path = "🦀️.rs"]
mod tests;
#[path = "🧳️staging.rs"]
mod staging_tests;
