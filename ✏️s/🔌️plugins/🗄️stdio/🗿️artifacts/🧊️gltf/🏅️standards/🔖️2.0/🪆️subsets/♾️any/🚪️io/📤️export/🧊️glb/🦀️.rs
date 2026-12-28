//! 🧊️ GLB container framing over an already serialized JSON payload.
use super::{CHUNK_TYPE_BIN, CHUNK_TYPE_JSON, GLB_MAGIC, GLB_VERSION};

fn align4(len: usize) -> usize { (len + 3) & !3 }

/// 📏️ The total padded container length, refused when it does not fit the 32-bit header.
fn glb_length(json_padded: usize, bin: Option<usize>) -> Result<u32, String> {
    let bin = bin.map_or(Some(0), |length| length.checked_add(3).and_then(|length| (length & !3).checked_add(8)));
    bin.and_then(|bin| bin.checked_add(json_padded)).and_then(|length| length.checked_add(20)).and_then(|length| u32::try_from(length).ok())
        .ok_or_else(|| "glb: the document exceeds the 4 GiB limit of the container; save it as .gltf instead".to_string())
}

/// 📦️ Reuses the serialized JSON allocation as the output container.
pub(super) fn pack_glb_bytes(mut output: Vec<u8>, bin: Option<&[u8]>) -> Result<Vec<u8>, String> {
    let json = output.len();
    let json_padded = align4(json);
    let total = glb_length(json_padded, bin.map(<[u8]>::len))?;
    output.try_reserve_exact(total as usize - json).map_err(|_| "glb: unable to reserve the output container".to_string())?;
    output.resize(20 + json_padded, b' ');
    output.copy_within(..json, 20);
    output[..4].copy_from_slice(GLB_MAGIC);
    output[4..8].copy_from_slice(&GLB_VERSION.to_le_bytes());
    output[8..12].copy_from_slice(&total.to_le_bytes());
    output[12..16].copy_from_slice(&(json_padded as u32).to_le_bytes());
    output[16..20].copy_from_slice(CHUNK_TYPE_JSON);
    if let Some(bin) = bin {
        output.extend_from_slice(&(align4(bin.len()) as u32).to_le_bytes());
        output.extend_from_slice(CHUNK_TYPE_BIN);
        output.extend_from_slice(bin);
        output.resize(total as usize, 0);
    }
    Ok(output)
}
