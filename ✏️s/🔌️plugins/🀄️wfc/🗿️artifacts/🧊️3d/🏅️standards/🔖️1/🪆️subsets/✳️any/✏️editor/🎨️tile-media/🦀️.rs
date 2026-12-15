//! 🎨️ Tile media authoring of the WFC 3D editor: the primitive shapes a tile can be given, their size inside the slot box and their colour. See [`super`].

use super::*;
use crate::schema::snapshot::Color;

//#region 🔖️TileMedia
/// 🧱️ The primitive ids `change-tile-media` offers, in the order the form lists them.
pub const WFC_3D_MEDIA_SHAPES: [&str; 3] = ["box", "wedge", "pyramid"];

/// 🔺️ A unit pyramid in tile space: a square base on `z = 0` and its apex above the base centre at `z = 1`.
fn unit_pyramid(color: Option<Color>) -> TileMedia3d {
    TileMedia3d::Mesh {
        positions: vec![0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.5, 0.5, 1.0],
        indices: vec![0, 2, 1, 0, 3, 2, 0, 1, 4, 1, 2, 4, 2, 3, 4, 3, 0, 4],
        color,
    }
}

fn invalid(reason: String) -> Fault {
    Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc3d.args.invalid"), reason)
}

/// 🎨️ `#rrggbb` or `#rrggbbaa` as a colour; the empty text is "no tint".
pub fn parse_media_color(text: &str) -> Result<Option<Color>, Fault> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }
    let hex = text.strip_prefix('#').filter(|hex| matches!(hex.len(), 6 | 8) && hex.bytes().all(|byte| byte.is_ascii_hexdigit())).ok_or_else(|| invalid(format!("colour '{text}' is not #rrggbb or #rrggbbaa")))?;
    let channel = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).map_err(|_| invalid(format!("colour '{text}' is not hexadecimal")));
    Ok(Some(Color { r: channel(0)?, g: channel(2)?, b: channel(4)?, a: if hex.len() == 8 { channel(6)? } else { 255 } }))
}

/// 📦️ The inline media of one primitive: its unit mesh scaled by `size` (fractions of the slot box, each in `(0, 1]`) from
/// the box's minimum corner, so a tile can fill its slot or sit as a smaller body inside it.
pub fn primitive_media(shape: &str, size: [f64; 3], color: Option<Color>) -> Result<TileMedia3d, Fault> {
    if size.iter().any(|extent| !(extent.is_finite() && *extent > 0.0 && *extent <= 1.0)) {
        return Err(invalid(format!("tile size {size:?} must be above 0 and at most 1 on every axis")));
    }
    let unit = match shape {
        "box" => crate::unit_box_media(color),
        "wedge" => crate::unit_wedge_media(color),
        "pyramid" => unit_pyramid(color),
        other => return Err(invalid(format!("tile shape '{other}' is not one of {WFC_3D_MEDIA_SHAPES:?}"))),
    };
    Ok(match unit {
        TileMedia3d::Mesh { positions, indices, color } => TileMedia3d::Mesh { positions: positions.chunks(3).flat_map(|corner| [corner[0] * size[0], corner[1] * size[1], corner[2] * size[2]]).collect(), indices, color },
        child @ TileMedia3d::MeshChild { .. } => child,
    })
}
//#endregion 🔖️TileMedia
