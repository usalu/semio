//! 📏️ glTF line topology and source-array addressing. See [the glTF specification](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html#meshes).

/// 📐️ Counts independent pairs, loop segments, or open strip segments.
pub fn glb_line_segment_count(mode: u8, vertices: u32) -> Result<u32, &'static str> {
    match mode {
        1 if vertices >= 2 && vertices.is_multiple_of(2) => Ok(vertices / 2),
        2 if vertices >= 2 => Ok(vertices),
        3 if vertices >= 2 => Ok(vertices - 1),
        _ => Err("GLB line primitive had no complete segment output"),
    }
}

/// 🔗️ Identifies the input positions of a decoded line segment.
pub fn glb_line_vertices(mode: u8, vertices: u32, segment: u32) -> Result<[u32; 2], &'static str> {
    if segment >= glb_line_segment_count(mode, vertices)? {
        return Err("GLB line cursor exceeded its source");
    }
    Ok(if mode == 1 { [segment * 2, segment * 2 + 1] } else { [segment, (segment + 1) % vertices] })
}
