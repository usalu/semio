//! 🎨️ General and typed geometry properties of entities.

use super::geometry::{turn, Point};
use super::modify::{dimension_common_mut, facing, plane};
use super::*;
use semio_s_artifact_stdio_dwg_snapshot_objects_entities::*;
use std::f64::consts::{PI, TAU};

/// ✍️ Edits the common data of the selected entities and of their sub-entities.
fn common_change(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, handles: &[u64], edit: impl Fn(&mut DwgEntityCommon)) -> DwgEditResult {
    let mut draft = Draft::new(drawing, header);
    let selected = draft.selected(handles)?;
    for handle in &selected {
        let children = sub_entities(draft.entity(*handle)?);
        for target in children.into_iter().chain([*handle]) {
            if draft.get(target).is_some() {
                draft.change_entity(target, |body| {
                    edit(body.common_mut());
                    Ok(())
                })?;
            }
        }
    }
    draft.selection = selected;
    draft.finish()
}

pub fn set_layer(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, handles: &[u64], layer: u64) -> DwgEditResult {
    let draft = Draft::new(drawing, header);
    draft.get(layer).and_then(layer_record).ok_or(DwgEditFault::MissingObject)?;
    draft.unlocked(layer)?;
    common_change(drawing, header, handles, |common| common.layer_handle = layer)
}

pub(crate) fn entity_color(color: DwgEditColor) -> Result<DwgEntityColor, DwgEditFault> {
    Ok(match color {
        DwgEditColor::ByLayer => DwgEntityColor { kind: DwgEntityColorKind::ByLayer, index: 256, ..Default::default() },
        DwgEditColor::ByBlock => DwgEntityColor { kind: DwgEntityColorKind::ByBlock, index: 0, ..Default::default() },
        DwgEditColor::Aci(0) => return Err(DwgEditFault::OutOfRange),
        DwgEditColor::Aci(index) => DwgEntityColor { kind: DwgEntityColorKind::Index, index: u16::from(index), ..Default::default() },
        DwgEditColor::True(rgb) if rgb > 0x00ff_ffff => return Err(DwgEditFault::OutOfRange),
        DwgEditColor::True(rgb) => DwgEntityColor { kind: DwgEntityColorKind::TrueColor, rgb: 0xc200_0000 | rgb, ..Default::default() },
    })
}

pub fn set_color(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, handles: &[u64], color: DwgEditColor) -> DwgEditResult {
    let color = entity_color(color)?;
    common_change(drawing, header, handles, |common| common.color = DwgEntityColor { transparency: common.color.transparency, ..color.clone() })
}

pub fn set_linetype(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, handles: &[u64], linetype: DwgEditLinetype) -> DwgEditResult {
    let (mode, handle) = match linetype {
        DwgEditLinetype::ByLayer => (DwgEntityReferenceMode::ByLayer, None),
        DwgEditLinetype::ByBlock => (DwgEntityReferenceMode::ByBlock, None),
        DwgEditLinetype::Continuous => (DwgEntityReferenceMode::Continuous, None),
        DwgEditLinetype::Named(handle) => {
            linetype_exists(&Draft::new(drawing, header), handle)?;
            (DwgEntityReferenceMode::Explicit, Some(handle))
        }
    };
    common_change(drawing, header, handles, |common| {
        common.linetype = mode;
        common.linetype_handle = handle;
    })
}

pub(crate) fn linetype_exists(draft: &Draft, handle: u64) -> Result<(), DwgEditFault> {
    match draft.require(handle)?.body.as_ref() {
        Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::Linetype(_))) => Ok(()),
        _ => Err(DwgEditFault::MissingObject),
    }
}

pub fn set_linetype_scale(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, handles: &[u64], scale: f64) -> DwgEditResult {
    let scale = positive(scale)?;
    common_change(drawing, header, handles, |common| common.linetype_scale = scale)
}

pub fn set_lineweight(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, handles: &[u64], weight: DwgEditLineweight) -> DwgEditResult {
    let code = lineweight_code(weight)?;
    common_change(drawing, header, handles, |common| common.lineweight = code)
}

pub fn set_visibility(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, handles: &[u64], visible: bool) -> DwgEditResult {
    common_change(drawing, header, handles, |common| common.invisible = u16::from(!visible))
}

/// 🔩️ One typed geometry field; points are world coordinates, angles radians.
#[derive(Clone, Debug, PartialEq)]
pub enum DwgEditProperty {
    Start([f64; 2]),
    End([f64; 2]),
    Center([f64; 2]),
    Position([f64; 2]),
    Radius(f64),
    StartAngle(f64),
    EndAngle(f64),
    MajorAxis([f64; 2]),
    AxisRatio(f64),
    StartParameter(f64),
    EndParameter(f64),
    Value(String),
    Height(f64),
    Rotation(f64),
    WidthFactor(f64),
    Oblique(f64),
    HorizontalAlignment(u16),
    VerticalAlignment(u16),
    Scale([f64; 2]),
    Closed(bool),
    ConstantWidth(f64),
    Elevation(f64),
    Thickness(f64),
}

impl DwgEditProperty {
    fn check(&self) -> Result<(), DwgEditFault> {
        use DwgEditProperty as P;
        match self {
            P::Start(point) | P::End(point) | P::Center(point) | P::Position(point) | P::MajorAxis(point) => finite(point),
            P::Radius(value) | P::Height(value) | P::WidthFactor(value) => positive(*value).map(|_| ()),
            P::AxisRatio(value) => positive(*value).and_then(|value| (value <= 1.0).then_some(()).ok_or(DwgEditFault::OutOfRange)),
            P::StartAngle(value) | P::EndAngle(value) | P::StartParameter(value) | P::EndParameter(value) | P::Rotation(value) | P::Oblique(value) | P::Elevation(value) | P::Thickness(value) => finite(&[*value]),
            P::ConstantWidth(value) => finite(&[*value]).and_then(|()| (*value >= 0.0).then_some(()).ok_or(DwgEditFault::OutOfRange)),
            P::Scale(factors) => positive(factors[0].abs()).and_then(|_| positive(factors[1].abs())).map(|_| ()),
            P::HorizontalAlignment(value) => (*value <= 5).then_some(()).ok_or(DwgEditFault::OutOfRange),
            P::VerticalAlignment(value) => (*value <= 3).then_some(()).ok_or(DwgEditFault::OutOfRange),
            P::Value(_) | P::Closed(_) => Ok(()),
        }
    }
}

fn set_point(values: &mut Vec<f64>, point: Point) {
    if values.len() < 2 {
        values.resize(3, 0.0);
    }
    values[..2].copy_from_slice(&point);
}

fn set_local(values: &mut Vec<f64>, extrusion: &[f64], point: Point) -> Result<(), DwgEditFault> {
    set_point(values, [point[0] * facing(extrusion)?, point[1]]);
    Ok(())
}

struct TextProperties<'a> {
    insertion: &'a mut Vec<f64>,
    alignment: &'a mut Option<Vec<f64>>,
    extrusion: &'a [f64],
    value: &'a mut String,
    height: &'a mut f64,
    rotation: &'a mut f64,
    width_factor: &'a mut f64,
    oblique: &'a mut f64,
    horizontal: &'a mut u16,
    vertical: &'a mut u16,
    elevation: &'a mut f64,
    thickness: &'a mut f64,
}

fn text_property(text: TextProperties<'_>, property: &DwgEditProperty) -> Result<(), DwgEditFault> {
    use DwgEditProperty as P;
    match property {
        P::Position(point) => {
            let before = plane(text.insertion);
            set_local(text.insertion, text.extrusion, *point)?;
            if let Some(alignment) = text.alignment.as_mut() {
                let moved = geometry::add(plane(alignment), geometry::sub(plane(text.insertion), before));
                set_point(alignment, moved);
            }
        }
        P::Value(value) => text.value.clone_from(value),
        P::Height(value) => *text.height = *value,
        P::Rotation(value) => *text.rotation = turn(*value),
        P::WidthFactor(value) => *text.width_factor = *value,
        P::Oblique(value) => *text.oblique = *value,
        P::HorizontalAlignment(value) => *text.horizontal = *value,
        P::VerticalAlignment(value) => *text.vertical = *value,
        P::Elevation(value) => *text.elevation = *value,
        P::Thickness(value) => *text.thickness = *value,
        _ => return Err(DwgEditFault::Unsupported),
    }
    if (*text.horizontal != 0 || *text.vertical != 0) && text.alignment.is_none() {
        *text.alignment = Some(text.insertion.clone());
    }
    Ok(())
}

fn apply_property(body: &mut DwgEntityBody, property: &DwgEditProperty) -> Result<(), DwgEditFault> {
    use DwgEditProperty as P;
    match (body, property) {
        (DwgEntityBody::Line(line), P::Start(point)) => set_point(&mut line.start, *point),
        (DwgEntityBody::Line(line), P::End(point)) => set_point(&mut line.end, *point),
        (DwgEntityBody::Line(line), P::Thickness(value)) => line.thickness = *value,
        (DwgEntityBody::Circle(circle), P::Center(point)) => set_local(&mut circle.center, &circle.extrusion, *point)?,
        (DwgEntityBody::Circle(circle), P::Radius(value)) => circle.radius = *value,
        (DwgEntityBody::Circle(circle), P::Thickness(value)) => circle.thickness = *value,
        (DwgEntityBody::Arc(arc), P::Center(point)) => set_local(&mut arc.center, &arc.extrusion, *point)?,
        (DwgEntityBody::Arc(arc), P::Radius(value)) => arc.radius = *value,
        (DwgEntityBody::Arc(arc), P::Thickness(value)) => arc.thickness = *value,
        (DwgEntityBody::Arc(arc), P::StartAngle(value)) => {
            if facing(&arc.extrusion)? < 0.0 {
                arc.end_angle = turn(PI - value);
            } else {
                arc.start_angle = turn(*value);
            }
        }
        (DwgEntityBody::Arc(arc), P::EndAngle(value)) => {
            if facing(&arc.extrusion)? < 0.0 {
                arc.start_angle = turn(PI - value);
            } else {
                arc.end_angle = turn(*value);
            }
        }
        (DwgEntityBody::Ellipse(ellipse), P::Center(point)) => set_point(&mut ellipse.center, *point),
        (DwgEntityBody::Ellipse(ellipse), P::MajorAxis(vector)) => {
            positive(geometry::length(*vector))?;
            set_point(&mut ellipse.major_axis, *vector);
        }
        (DwgEntityBody::Ellipse(ellipse), P::AxisRatio(value)) => ellipse.axis_ratio = *value,
        (DwgEntityBody::Ellipse(ellipse), P::StartParameter(value)) => ellipse.start_parameter = turn(*value),
        (DwgEntityBody::Ellipse(ellipse), P::EndParameter(value)) => ellipse.end_parameter = if *value >= TAU { TAU } else { turn(*value) },
        (DwgEntityBody::Point(point), P::Position(at)) => set_point(&mut point.point, *at),
        (DwgEntityBody::Point(point), P::Thickness(value)) => point.thickness = *value,
        (DwgEntityBody::LwPolyline(polyline), P::Closed(closed)) => polyline.closed = *closed,
        (DwgEntityBody::LwPolyline(polyline), P::ConstantWidth(width)) => {
            polyline.constant_width = (*width > 0.0).then_some(*width);
            polyline.vertices.iter_mut().for_each(|vertex| (vertex.start_width, vertex.end_width) = (None, None));
        }
        (DwgEntityBody::LwPolyline(polyline), P::Elevation(value)) => polyline.elevation = *value,
        (DwgEntityBody::LwPolyline(polyline), P::Thickness(value)) => polyline.thickness = *value,
        (DwgEntityBody::Polyline2d(polyline), P::Closed(closed)) => polyline.flags = (polyline.flags & !1) | u16::from(*closed),
        (DwgEntityBody::Polyline2d(polyline), P::Elevation(value)) => polyline.elevation = *value,
        (DwgEntityBody::Polyline3d(polyline), P::Closed(closed)) => polyline.flags = (polyline.flags & !1) | u8::from(*closed),
        (DwgEntityBody::Text(text), property) => text_property(TextProperties { insertion: &mut text.insertion, alignment: &mut text.alignment, extrusion: &text.extrusion, value: &mut text.value, height: &mut text.height, rotation: &mut text.rotation, width_factor: &mut text.width_factor, oblique: &mut text.oblique_angle, horizontal: &mut text.horizontal_alignment, vertical: &mut text.vertical_alignment, elevation: &mut text.elevation, thickness: &mut text.thickness }, property)?,
        (DwgEntityBody::Attribute(text) | DwgEntityBody::AttributeDefinition(text), property) => text_property(TextProperties { insertion: &mut text.insertion, alignment: &mut text.alignment, extrusion: &text.extrusion, value: &mut text.value, height: &mut text.height, rotation: &mut text.rotation, width_factor: &mut text.width_factor, oblique: &mut text.oblique_angle, horizontal: &mut text.horizontal_alignment, vertical: &mut text.vertical_alignment, elevation: &mut text.elevation, thickness: &mut text.thickness }, property)?,
        (DwgEntityBody::MText(text), P::Position(point)) => set_point(&mut text.insertion, *point),
        (DwgEntityBody::MText(text), P::Value(value)) => text.value = value.replace('\n', "\\P"),
        (DwgEntityBody::MText(text), P::Height(value)) => text.height = *value,
        (DwgEntityBody::MText(text), P::Rotation(value)) => text.x_axis_direction = vec![value.cos(), value.sin(), 0.0],
        (DwgEntityBody::Insert(insert), P::Position(point)) => set_local(&mut insert.insertion, &insert.extrusion, *point)?,
        (DwgEntityBody::Insert(insert), P::Rotation(value)) => insert.rotation = turn(*value),
        (DwgEntityBody::Insert(insert), P::Scale(factors)) => insert.scale = vec![factors[0], factors[1], factors[0].abs()],
        (body, P::Value(value)) => {
            let dimension = dimension_common_mut(body).ok_or(DwgEditFault::Unsupported)?;
            dimension.user_text.clone_from(value);
            dimension.dimension_block_handle = None;
        }
        _ => return Err(DwgEditFault::Unsupported),
    }
    Ok(())
}

pub fn set_property(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, handles: &[u64], property: DwgEditProperty) -> DwgEditResult {
    property.check()?;
    let mut draft = Draft::new(drawing, header);
    let mut seen = HashSet::new();
    let selected: Vec<u64> = handles.iter().copied().filter(|handle| seen.insert(*handle)).collect();
    if selected.is_empty() {
        return Err(DwgEditFault::EmptySelection);
    }
    for handle in &selected {
        draft.editable(*handle)?;
        draft.change_entity(*handle, |body| apply_property(body, &property))?;
    }
    draft.selection = selected;
    draft.finish()
}
