//! 🚪️ Drawing to the semio drawing hub: the projection the DXF and DWG writers share, one hub layer per top-level drawing layer.

use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioQuaternion;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioTransform;
use semio_s_artifact_draw_drawing_model::PathSegment;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::PathSegment as SemioPathSegment;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
use semio_s_artifact_draw_drawing_model::FillStyle;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioRgba;
use semio_s_artifact_draw_drawing_model::StrokeStyle;
use semio_s_artifact_draw_drawing_scene::preparation::{DocumentSceneContent,DocumentSceneNode};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::DrawStyle as SemioDrawStyle;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::DrawNode as SemioDrawNode;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::STDIO_SEMIODRAWING_DOCUMENT_SCHEMA;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::DrawCanvas as SemioDrawCanvas;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::DrawLayer as SemioDrawLayer;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::SemioDrawingSnapshot;
/// 🌉️ [DrawingTransform]'s 6-value affine matrix → semio's [SemioTransform] (Z-only rotation
/// quaternion, axis scale, zero-z translation) — the same decomposition stdio's own svg↔drawing
/// bridge applies on its side (`matrix_to_semio_transform` in that leaf).
fn matrix_to_semio_transform(matrix: [f64; 6]) -> SemioTransform {
    let transform = semio_s_artifact_draw_drawing_model::affine::drawing_matrix_to_transform(matrix);
    SemioTransform {
        translation: SemioPoint3 { x: transform.x, y: transform.y, z: 0.0 },
        rotation: SemioQuaternion { x: 0.0, y: 0.0, z: (transform.rotation / 2.0).sin(), w: (transform.rotation / 2.0).cos() },
        scale: SemioPoint3 { x: transform.scale_x, y: transform.scale_y, z: 1.0 },
    }
}

/// ✏️ Drawing's own [PathSegment] → semio's [SemioPathSegment] — same SVG-command grammar, field
/// renames only (no geometry recomputed).
fn to_semio_path_segment(segment: &PathSegment) -> SemioPathSegment {
    match *segment {
        PathSegment::Move { to } => SemioPathSegment::MoveTo { to: SemioPoint2 { x: to[0], y: to[1] } },
        PathSegment::Line { to } => SemioPathSegment::LineTo { to: SemioPoint2 { x: to[0], y: to[1] } },
        PathSegment::Quad { ctrl, to } => SemioPathSegment::QuadTo { c: SemioPoint2 { x: ctrl[0], y: ctrl[1] }, to: SemioPoint2 { x: to[0], y: to[1] } },
        PathSegment::Cubic { ctrl1, ctrl2, to } => SemioPathSegment::CubicTo { c1: SemioPoint2 { x: ctrl1[0], y: ctrl1[1] }, c2: SemioPoint2 { x: ctrl2[0], y: ctrl2[1] }, to: SemioPoint2 { x: to[0], y: to[1] } },
        PathSegment::Arc { rx, ry, rotation, large_arc, sweep, to } => SemioPathSegment::ArcTo { rx, ry, x_rotation: rotation, large_arc, sweep, to: SemioPoint2 { x: to[0], y: to[1] } },
        PathSegment::Close => SemioPathSegment::Close,
    }
}

/// 🎨️ [FillStyle::Solid]/[StrokeStyle] → [SemioRgba] — `DrawingStyle` is solid-color-only, so
/// gradients have no representable equivalent and are honestly dropped (matching the pre-migration
/// SVG renderer's own gradient fallback: no fill, not a fabricated flat color).
fn solid_fill_to_semio_rgba(fill: &FillStyle) -> Option<SemioRgba> {
    match fill {
        FillStyle::Solid { color } => Some(SemioRgba { r: color[0] as f32, g: color[1] as f32, b: color[2] as f32, a: color[3] as f32 }),
        FillStyle::LinearGradient { .. } | FillStyle::RadialGradient { .. } | FillStyle::ConicGradient { .. } | FillStyle::Pattern { .. } => None,
    }
}

/// 🎨️ Interns one completed scene node's fill/stroke/opacity as a named [SemioDrawStyle] and returns
/// its name, or `None` when the node carries no representable presentation at all. 🕳️ stdio_gap:
/// `blend_mode`/`fill_rule` have no `DrawingStyle` field and `Group`/`Image` nodes have no opacity
/// slot at all (only `Path`/`Text` reference a style) — both honestly dropped, not fabricated.
fn intern_semio_style(styles: &mut Vec<SemioDrawStyle>, fill: Option<&FillStyle>, stroke: Option<&StrokeStyle>, opacity: f64) -> Option<String> {
    let fill = fill.and_then(solid_fill_to_semio_rgba);
    let stroke_width = stroke.map(|style| style.width);
    let stroke = stroke.map(|style| SemioRgba { r: style.color[0] as f32, g: style.color[1] as f32, b: style.color[2] as f32, a: style.color[3] as f32 });
    let opacity = if (opacity - 1.0).abs() > f64::EPSILON { Some(opacity as f32) } else { None };
    if fill.is_none() && stroke.is_none() && opacity.is_none() {
        return None;
    }
    let name = format!("style{}", styles.len());
    styles.push(SemioDrawStyle { name: name.clone(), fill, stroke, stroke_width, opacity, paint: None });
    Some(name)
}

/// 🖍️ One completed scene node → semio's recursive [SemioDrawNode]: each becomes its own `Group`
/// carrying the node's baked world transform, wrapping exactly one Path/Text leaf. Images and group
/// records have no representable DXF/DWG entity and are dropped by every semio drawing writer.
pub fn semio_drawing_node_from_plan_node(node: &DocumentSceneNode, styles: &mut Vec<SemioDrawStyle>) -> Option<SemioDrawNode> {
    if !node.visible {
        return None;
    }
    match &node.content {
        DocumentSceneContent::Glyphs { content, x, y, size, font_family, fill, stroke, .. } => {
            let family_metadata = semio_s_artifact_stdio_semio_drawing::schema::snapshot::DrawingNamedFamily::new(font_family.catalog_family().into()).ok()?;
            let size_metadata = semio_s_artifact_stdio_semio_drawing::schema::snapshot::DrawingSourceTextSize::unitless(*size).ok()?;
            let style = intern_semio_style(styles, fill.as_ref(), stroke.as_ref(), node.opacity);
            let children = vec![SemioDrawNode::Text { value: content.clone(), at: SemioPoint2 { x: 0.0, y: *size }, style, metadata: Some(semio_s_artifact_stdio_semio_drawing::schema::snapshot::DrawingSourceTextMetadata { family: Some(family_metadata), size: Some(size_metadata), transform: None }) }];
            Some(SemioDrawNode::Group { transform: matrix_to_semio_transform(semio_s_artifact_draw_drawing_geometry::multiply(node.transform, [1.0, 0.0, 0.0, 1.0, *x, *y])), children })
        }
        DocumentSceneContent::Path { segments, fill, stroke, .. } if !segments.is_empty() => {
            let style = intern_semio_style(styles, fill.as_ref(), stroke.as_ref(), node.opacity);
            let segments: Vec<SemioPathSegment> = segments.iter().map(to_semio_path_segment).collect();
            Some(SemioDrawNode::Group { transform: matrix_to_semio_transform(node.transform), children: vec![SemioDrawNode::Path { segments, style }] })
        }
        _ => None,
    }
}

/// 🗂️ One empty hub layer per top-level drawing layer; the layer names, made unique, are what DXF and DWG call them.
pub fn semio_drawing_layers(names: impl IntoIterator<Item = String>) -> Vec<SemioDrawLayer> {
    let mut layers: Vec<SemioDrawLayer> = Vec::new();
    for name in names {
        let base = if name.trim().is_empty() { "0".to_string() } else { name };
        let mut unique = base.clone();
        let mut repeat = 1;
        while layers.iter().any(|layer| layer.name == unique) {
            repeat += 1;
            unique = format!("{base} {repeat}");
        }
        layers.push(SemioDrawLayer { id: unique.clone(), name: unique, visible: true, root: SemioDrawNode::Group { transform: SemioTransform::identity(), children: Vec::new() } });
    }
    layers
}

/// 📥️ Puts a projected scene node into the hub layer of its top-level drawing layer.
pub fn semio_drawing_place(layers: &mut [SemioDrawLayer], node: &DocumentSceneNode, child: SemioDrawNode) {
    let index = node.source_path.first().map_or(0, |index| usize::from(*index));
    if let Some(SemioDrawNode::Group { children, .. }) = layers.get_mut(index).map(|layer| &mut layer.root) {
        children.push(child);
    }
}

/// 🌉️ The semio drawing snapshot shell around already projected styles and layers — the semio hub
/// side of drawing's domain↔semio bridge, assembled by the owned export job after its completed scene.
pub fn semio_drawing_snapshot(canvas: (u32, u32), styles: Vec<SemioDrawStyle>, mut layers: Vec<SemioDrawLayer>) -> SemioDrawingSnapshot {
    layers.retain(|layer| !matches!(&layer.root, SemioDrawNode::Group { children, .. } if children.is_empty()));
    SemioDrawingSnapshot {
        schema: STDIO_SEMIODRAWING_DOCUMENT_SCHEMA.into(),
        canvas: SemioDrawCanvas { width: canvas.0 as f64, height: canvas.1 as f64, background: None },
        styles,
        layers,
    }
}
