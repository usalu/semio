//! 📥️ block2d ← dxf: a drawing's outline and handle circles read back into the node kind.
use crate::picture::{read_picture, PictureFormat};
use semio_framework_diagnostic::notice::Noticed;
use semio_s_artifact_block_2d_model::Block2dSnapshot;

pub fn deserialize_reporting(bytes: &[u8], base: &Block2dSnapshot) -> Result<Noticed<Block2dSnapshot>, String> {
    read_picture(bytes, PictureFormat::Dxf, base)
}
