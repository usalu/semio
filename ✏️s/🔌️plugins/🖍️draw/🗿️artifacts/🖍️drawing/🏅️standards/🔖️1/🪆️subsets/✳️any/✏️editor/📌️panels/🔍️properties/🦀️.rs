//! 🔍️ Selection-aware, localized layer inspection through undoable semantic commands.
#[path="🎬️actions/🦀️.rs"]
pub mod selection_actions;
#[path="🎚️transform/🦀️.rs"]
pub mod transform_section;
#[path="🧱️pattern/🦀️.rs"]
mod pattern;
use crate::terminology::DrawingPlayLabels;
use crate::{drawing_play_action, ui_value_list, ui_value_map, ui_value_text, ui_value_number};
use semio_s_artifact_draw_drawing_model::{selected_drawing_layers, layer_base};
use semio_s_artifact_draw_drawing_geometry::handles::gradient::DrawingPaintSlot;
fn color_text(color:[f64;4])->UiAssemblyResult<String>{let mut accepted=|_|true;let mut control=semio_framework_value::NativeEncodeControl::new(7,&mut accepted);semio_s_artifact_draw_drawing_io::text::color::encode_color_text(color,&mut control).map_err(|_|error())}
fn dash_text(samples:Option<&semio_framework_value_persistent::list::PagedList<f64,{usize::MAX}>>)->UiAssemblyResult<String>{let mut values=[0.0;64];let length=samples.map_or(0,|samples|samples.len());if length>64{return Err(error());}if let Some(samples)=samples{for(index,sample)in samples.iter().enumerate(){values[index]=*sample;}}let mut accepted=|_|true;let mut control=semio_framework_value::NativeEncodeControl::new(128,&mut accepted);semio_s_artifact_draw_drawing_io::text::dash::encode_dash_text(Some(&values[..length]),&mut control).map_err(|_|error())}
use semio_s_artifact_draw_drawing_model::{DrawingLayerNode, FillStyle, PathSegment};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_plugin::plugin_app_close_prelude::{InputKind, Trigger};
use semio_plugin::{Buildable, HasBase, HasChildren};
use semio_plugin::BuiltNode;
use semio_ui_locale::LabelText;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::PluginAssemblyError;
use semio_plugin::tree_window_item;
use semio_plugin::TreeWindows;
use semio_plugin::UiAssemblyResult;
use semio_plugin::UiText;
use semio_ui_contract as ui;
use semio_ui_contract::HasStackLayout;

pub const DRAWING_PLAY_BODY_PROPERTIES: &str = "drawing.play.properties";
pub const ROOT: &str = "drawing-inspector";

pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_ID.into()),
        label: LocalizedLabel::native("Inspection", "Inspektion"),
        group: PanelGroup::Details,
        body_key: Some(DRAWING_PLAY_BODY_PROPERTIES.into()),
        children: Vec::new(),
    }
}

fn error() -> PluginAssemblyError {
    PluginAssemblyError::new("drawing.inspector.capacity", "Drawing inspector exceeds its UI capacity")
}

fn text(value: &str) -> UiAssemblyResult<UiText> {
    UiText::try_from_str(value).ok_or_else(error)
}


struct Field {
    key: &'static str,
    label: LabelText,
    value: String,
    kind: InputKind,
    toggle: bool,
    min: Option<f64>,
    max: Option<f64>,
}

fn fields(document: &DrawingSnapshot, layer: &DrawingLayerNode, labels: &DrawingPlayLabels) -> UiAssemblyResult<Vec<Field>> {
    let base = layer_base(layer);
    let fill = match &base.attributes.fill { Some(FillStyle::Solid { color }) => color_text(*color)?, _ => String::new() };
    let stroke_color = base.attributes.stroke.as_ref().map(|stroke| color_text(stroke.color)).transpose()?.unwrap_or_else(|| "#000000".into());
    let mut rows = Vec::new();
    for (key, label, value, kind, toggle, min, max) in [
        ("name", labels.name, base.name.to_string_owner(), InputKind::Text, false, None, None),
        ("visible", labels.visible, base.visible.to_string().into(), InputKind::Text, true, None, None),
        ("locked", labels.locked, base.locked.to_string().into(), InputKind::Text, true, None, None),
        ("opacity", labels.opacity, base.opacity.to_string().into(), InputKind::Number, false, Some(0.0), Some(1.0)),
        ("blendMode", labels.blend_mode, base.blend_mode.to_string_owner(), InputKind::Text, false, None, None),
        ("fillRule", labels.fill_rule, base.attributes.fill_rule.as_str().into(), InputKind::Text, false, None, None),
        ("fillEnabled", labels.fill_enabled, base.attributes.fill.is_some().to_string().into(), InputKind::Text, true, None, None),
        ("strokeEnabled", labels.stroke_enabled, base.attributes.stroke.is_some().to_string().into(), InputKind::Text, true, None, None),
        ("strokeColor", labels.stroke_color, stroke_color, InputKind::Color, false, None, None),
        ("fillColor", labels.fill, fill.into(), InputKind::Color, false, None, None),
        ("strokeWidth", labels.stroke_width, base.attributes.stroke.as_ref().map_or(0.0, |stroke| stroke.width).to_string().into(), InputKind::Number, false, Some(0.0), None),
        ("strokeCap", labels.stroke_cap, base.attributes.stroke.as_ref().map_or("butt", |stroke| stroke.cap.as_str()).into(), InputKind::Text, false, None, None),
        ("strokeJoin", labels.stroke_join, base.attributes.stroke.as_ref().map_or("miter", |stroke| stroke.join.as_str()).into(), InputKind::Text, false, None, None),
        ("strokeDash", labels.stroke_dash, dash_text(base.attributes.stroke.as_ref().and_then(|stroke|stroke.dash.as_ref()))?, InputKind::Text, false, None, None),
        ("strokeMiterLimit", labels.stroke_miter_limit, base.attributes.stroke.as_ref().map_or(4.0, |stroke| stroke.miter_limit_or_default()).to_string().into(), InputKind::Number, false, Some(1.0), Some(1000.0)),
        ("strokeDashOffset", labels.stroke_dash_offset, base.attributes.stroke.as_ref().and_then(|stroke| stroke.dash_offset).unwrap_or(0.0).to_string().into(), InputKind::Number, false, None, None),
        ("strokeAlign", labels.stroke_align, base.attributes.stroke.as_ref().and_then(|stroke| stroke.align.as_ref()).map_or("center", |align| align.as_str()).into(), InputKind::Text, false, None, None),
        ("strokeStartArrow", labels.stroke_start_arrow, base.attributes.stroke.as_ref().and_then(|stroke| stroke.start_arrow.as_ref()).map_or("none", |arrow| arrow.as_str()).into(), InputKind::Text, false, None, None),
        ("strokeEndArrow", labels.stroke_end_arrow, base.attributes.stroke.as_ref().and_then(|stroke| stroke.end_arrow.as_ref()).map_or("none", |arrow| arrow.as_str()).into(), InputKind::Text, false, None, None),
    ] {
        rows.push(Field { key, label, value, kind, toggle, min, max });
    }
    if let DrawingLayerNode::Shape(shape)=layer {
        use semio_s_artifact_draw_drawing_model::shape_geometry::{ShapeCoordinateField as Coordinate, shape_coordinate};
        let geometry=[(Coordinate::RectX,labels.position_x),(Coordinate::RectY,labels.position_y),(Coordinate::RectWidth,labels.width),(Coordinate::RectHeight,labels.height),(Coordinate::EllipseCx,labels.gradient_center_x),(Coordinate::EllipseCy,labels.gradient_center_y),(Coordinate::EllipseRx,labels.radius_x),(Coordinate::EllipseRy,labels.radius_y),(Coordinate::CircleCx,labels.gradient_center_x),(Coordinate::CircleCy,labels.gradient_center_y),(Coordinate::CircleR,labels.gradient_radius),(Coordinate::LineX1,labels.gradient_start_x),(Coordinate::LineY1,labels.gradient_start_y),(Coordinate::LineX2,labels.gradient_end_x),(Coordinate::LineY2,labels.gradient_end_y)];
        for (coordinate,label) in geometry {
            if let Ok(value)=shape_coordinate(shape,&coordinate,None){rows.push(Field{key:coordinate.as_str(),label,value:value.to_string(),kind:InputKind::Number,toggle:false,min:coordinate.nonnegative().then_some(0.0),max:None});}
        }
    }
    if let DrawingLayerNode::Image(image)=layer {
        rows.push(Field{key:"imageKey",label:labels.image_key,value:image.image_key.to_string_owner(),kind:InputKind::Text,toggle:false,min:None,max:None});
        for (key,label,value) in [("imageWidth",labels.width,image.width),("imageHeight",labels.height,image.height)]{rows.push(Field{key,label,value:value.to_string(),kind:InputKind::Number,toggle:false,min:Some(0.000001),max:None});}
        if let Some(asset)=document.assets.get(&image.image_key.to_string_owner()){
            let[x,y,across,down]=image.crop.map_or([0.0,0.0,f64::from(asset.width),f64::from(asset.height)],|crop|crop.rectangle());
            for(key,label,value,min,max)in[("imageCropX",labels.image_crop_x,x,0.0,asset.width),("imageCropY",labels.image_crop_y,y,0.0,asset.height),("imageCropWidth",labels.image_crop_width,across,1.0,asset.width),("imageCropHeight",labels.image_crop_height,down,1.0,asset.height)]{rows.push(Field{key,label,value:value.to_string(),kind:InputKind::Number,toggle:false,min:Some(min),max:Some(f64::from(max))});}
        }
    }
    let compositing = base.attributes.compositing.as_ref();
    rows.push(Field{key:"layerBlur",label:labels.layer_blur,value:compositing.and_then(|value|value.blur).unwrap_or(0.0).to_string(),kind:InputKind::Number,toggle:false,min:Some(0.0),max:Some(semio_s_artifact_draw_drawing_model::compositing::MAX_EFFECT_BLUR)});
    let shadow = compositing.and_then(|value|value.shadow);
    rows.push(Field{key:"shadowEnabled",label:labels.drop_shadow,value:shadow.is_some().to_string(),kind:InputKind::Text,toggle:true,min:None,max:None});
    if let Some(shadow)=shadow {
        rows.push(Field{key:"shadowColor",label:labels.shadow_color,value:color_text(shadow.color)?,kind:InputKind::Color,toggle:false,min:None,max:None});
        for (key,label,value,min,max) in [("shadowOpacity",labels.shadow_opacity,shadow.color[3],Some(0.0),Some(1.0)),("shadowOffsetX",labels.shadow_offset_x,shadow.dx,None,None),("shadowOffsetY",labels.shadow_offset_y,shadow.dy,None,None),("shadowBlur",labels.shadow_blur,shadow.blur,Some(0.0),Some(semio_s_artifact_draw_drawing_model::compositing::MAX_EFFECT_BLUR))] {rows.push(Field{key,label,value:value.to_string(),kind:InputKind::Number,toggle:false,min,max});}
    }
    if let DrawingLayerNode::Group(_)=layer {rows.push(Field{key:"maskMode",label:labels.mask_mode,value:compositing.and_then(|value|value.mask.as_ref()).map_or("none",|mask|match mask.mode {semio_s_artifact_draw_drawing_model::compositing::DrawingMaskMode::Clip=>"clip",semio_s_artifact_draw_drawing_model::compositing::DrawingMaskMode::Alpha=>"alpha",semio_s_artifact_draw_drawing_model::compositing::DrawingMaskMode::Luminance=>"luminance"}).into(),kind:InputKind::Text,toggle:false,min:None,max:None});}
    if let DrawingLayerNode::Group(group)=layer {rows.push(Field {key:"isolation",label:labels.isolation,value:group.isolation.to_string(),kind:InputKind::Text,toggle:true,min:None,max:None});}
    if let DrawingLayerNode::Text(text) = layer {
        rows.push(Field { key: "textContent", label: labels.text_content, value: text.content.to_string_owner(), kind: InputKind::LongText, toggle: false, min: None, max: None });
        rows.push(Field { key: "textSize", label: labels.text_size, value: text.size.to_string(), kind: InputKind::Number, toggle: false, min: Some(0.1), max: None });
        rows.push(Field{key:"fontFamily",label:labels.font_family,value:text.font_family.as_str().into(),kind:InputKind::Text,toggle:false,min:None,max:None});
        let typography=text.typography.unwrap_or_default();
        rows.push(Field{key:"textWeight",label:labels.text_weight,value:typography.weight_or_default().to_string(),kind:InputKind::Text,toggle:false,min:None,max:None});
        if text.font_family.has_italic() {rows.push(Field{key:"textItalic",label:labels.text_italic,value:typography.italic_or_default().to_string(),kind:InputKind::Text,toggle:true,min:None,max:None});}
        rows.push(Field{key:"textAlign",label:labels.text_alignment,value:typography.alignment().as_str().into(),kind:InputKind::Text,toggle:false,min:None,max:None});
        for(key,label,value,min,max) in [("textBoxWidth",labels.text_box_width,typography.box_width.unwrap_or(0.0),Some(0.0),None),("textLineHeight",labels.text_line_height,typography.line_height_or_default(),Some(0.1),Some(16.0)),("textLetterSpacing",labels.text_letter_spacing,typography.letter_spacing_or_default(),None,None)]{rows.push(Field{key,label,value:value.to_string(),kind:InputKind::Number,toggle:false,min,max});}
        if let Some(path)=&text.path {
            rows.push(Field{key:"textPathStartOffset",label:labels.text_path_start_offset,value:path.start_offset.to_string(),kind:InputKind::Number,toggle:false,min:None,max:None});
            rows.push(Field{key:"textPathSide",label:labels.text_path_side,value:path.side.as_str().into(),kind:InputKind::Text,toggle:false,min:None,max:None});
        }
    }
    if let DrawingLayerNode::Trace(trace) = layer {
        rows.push(Field { key: "traceThreshold", label: labels.trace_threshold, value: trace.params.threshold.to_string(), kind: InputKind::Number, toggle: false, min: Some(0.0), max: Some(1.0) });
        rows.push(Field { key: "traceSimplify", label: labels.simplify, value: trace.params.simplify_epsilon.to_string(), kind: InputKind::Number, toggle: false, min: Some(0.0), max: None });
    }
    if let DrawingLayerNode::Boolean(boolean) = layer {
        rows.push(Field { key: "booleanOperation", label: labels.boolean_operation, value: boolean.operation.to_string_owner(), kind: InputKind::Text, toggle: false, min: None, max: None });
    }
    Ok(rows)
}

fn field_row(document: &DrawingSnapshot, field: &Field, selected: &[&DrawingLayerNode], mixed: bool, swatches: &[String], labels: &DrawingPlayLabels) -> UiAssemblyResult<BuiltNode> {
    let args = ui_value_map([
        ("field", ui_value_text(field.key)?),
        ("layerIds", ui_value_list(selected.iter().map(|layer| ui_value_text(&layer_base(layer).id)).collect::<UiAssemblyResult<Vec<_>>>()?)?),
    ])?;
    let (action, args) = drawing_play_action("patchLayers", Some(args))?;
    let args = args.ok_or_else(error)?;
    let id = format!("{ROOT}.{}.input", field.key);
    let disabled = selected.iter().any(|layer| semio_s_artifact_draw_drawing_model::drawing_layer_is_locked(document, &layer_base(layer).id)) && !matches!(field.key, "locked" | "visible");
    let control = if field.toggle && !mixed {
        ui::toggle(field.value == "true").try_id(&id).map_err(|_| error())?.try_label(field.label.as_str()).map_err(|_| error())?.disabled(disabled)
            .try_on_with(Trigger::Change, action, args).map_err(|_| error())?.try_build().map_err(|_| error())?
    } else if field.toggle || matches!(field.key, "blendMode" | "booleanOperation" | "strokeCap" | "strokeJoin" | "strokeAlign" | "strokeStartArrow" | "strokeEndArrow" | "fillRule" | "fontFamily" | "textWeight" | "textAlign" | "textPathSide" | "maskMode") {
        let choices: &[(&str, LabelText)] = if field.toggle {
            &[("false",labels.toggle_off),("true",labels.toggle_on)]
        } else if field.key == "blendMode" {
            &[("normal", labels.blend_normal), ("multiply", labels.blend_multiply), ("screen", labels.blend_screen), ("overlay", labels.blend_overlay), ("darken", labels.blend_darken), ("lighten", labels.blend_lighten), ("colorDodge", labels.blend_color_dodge), ("colorBurn", labels.blend_color_burn), ("hardLight", labels.blend_hard_light), ("softLight", labels.blend_soft_light), ("difference", labels.blend_difference), ("exclusion", labels.blend_exclusion), ("hue", labels.blend_hue), ("saturation", labels.blend_saturation), ("color", labels.blend_color), ("luminosity", labels.blend_luminosity)]
        } else if field.key=="fontFamily" {
            &[("anta",labels.font_anta),("kellySlab",labels.font_kelly_slab),("shareTechMono",labels.font_share_tech_mono),("notoEmoji",labels.font_noto_emoji),("libertinusSerif",labels.font_libertinus_serif)]
        } else if field.key == "textWeight" {
            if selected.iter().all(|layer| matches!(layer, DrawingLayerNode::Text(body) if body.font_family.has_face(700, body.typography.unwrap_or_default().italic_or_default()))) { &[("400",labels.text_weight_regular),("700",labels.text_weight_bold)] } else { &[("400",labels.text_weight_regular)] }
        } else if field.key == "maskMode" {
            &[("none",labels.mask_none),("clip",labels.mask_clip),("alpha",labels.mask_alpha),("luminance",labels.mask_luminance)]
        } else if field.key == "textPathSide" {
            &[("left",labels.text_path_side_left),("right",labels.text_path_side_right)]
        } else if field.key == "textAlign" {
            &[("start",labels.text_align_start),("center",labels.contour_centre),("end",labels.text_align_end)]
        } else if field.key == "fillRule" {
            &[("evenodd",labels.fill_evenodd),("nonzero",labels.fill_nonzero)]
        } else if field.key == "strokeCap" {
            &[("butt", labels.cap_butt), ("round", labels.stroke_round), ("square", labels.cap_square)]
        } else if field.key == "strokeJoin" {
            &[("miter", labels.join_miter), ("round", labels.stroke_round), ("bevel", labels.join_bevel)]
        } else if field.key == "strokeAlign" {
            &[("center", labels.contour_centre), ("inside", labels.contour_inside), ("outside", labels.contour_outside)]
        } else if matches!(field.key, "strokeStartArrow" | "strokeEndArrow") {
            &[("none", labels.arrow_none), ("arrow", labels.arrow_open), ("triangle", labels.arrow_triangle), ("circle", labels.arrow_circle), ("square", labels.cap_square), ("bar", labels.arrow_bar)]
        } else { &[("union", labels.boolean_union), ("intersection", labels.boolean_intersect), ("difference", labels.boolean_subtract), ("xor", labels.boolean_exclude)] };
        let mut input = ui::select(text(if mixed { "" } else { &field.value })?).try_id(&id).map_err(|_| error())?.try_label(field.label.as_str()).map_err(|_| error())?.disabled(disabled);
        if mixed { input = input.placeholder(ui::Label(text(labels.mixed.as_str())?)); }
        for (value, label) in choices { input = input.try_item(text(value)?, ui::Label(text(label.as_str())?)).map_err(|_| error())?; }
        input.try_on_with(Trigger::Change, action, args).map_err(|_| error())?.try_build().map_err(|_| error())?
    } else {
        let mut input = ui::input(field.kind).value(text(if mixed { "" } else { &field.value })?).try_id(&id).map_err(|_| error())?.try_label(field.label.as_str()).map_err(|_| error())?.disabled(disabled);
        let live = matches!(field.key, "textPathStartOffset" | "fillColor" | "strokeColor" | "strokeWidth" | "opacity" | "layerBlur" | "shadowColor" | "shadowOpacity" | "shadowOffsetX" | "shadowOffsetY" | "shadowBlur");
        if !live { input = input.commit(text("blur")?); }
        if mixed { input = input.placeholder(ui::Label(text(labels.mixed.as_str())?)); }
        else if field.key == "name" { if let Some(layer) = selected.first() { input = input.placeholder(ui::Label(text(&crate::terminology::layer_display_name(layer, labels))?)); } }
        if let Some(min) = field.min { input = input.min(min); }
        if let Some(max) = field.max { input = input.max(max); }
        if field.kind == InputKind::Number { input = input.step(match field.key { "opacity" | "traceThreshold" => 0.01, "textPathStartOffset" => 1.0, _ => 0.1 }); }
        input.try_on_with(if live { Trigger::Change } else { Trigger::Commit }, action, args).map_err(|_| error())?.try_build().map_err(|_| error())?
    };
    let mut row = ui::tree_item(ui::Label(text(field.label.as_str())?)).try_id(format!("{ROOT}.{}", field.key)).map_err(|_| error())?.try_child(control).map_err(|_| error())?;
    if field.kind == InputKind::Color && !disabled && !swatches.is_empty() {
        row = row.try_child(swatch_row(field, selected, swatches, labels.document_colour.as_str())?).map_err(|_| error())?;
    }
    row.try_build().map_err(|_| error())
}

/// 🖍️ One click sets the colour field of every selected layer to a colour the document already uses.
fn swatch_row(field: &Field, selected: &[&DrawingLayerNode], swatches: &[String], name: &str) -> UiAssemblyResult<BuiltNode> {
    let mut row = ui::row().wrap(true).try_id(format!("{ROOT}.{}.swatches", field.key)).map_err(|_| error())?;
    for (index, color) in swatches.iter().enumerate() {
        let args = ui_value_map([
            ("field", ui_value_text(field.key)?),
            ("layerIds", ui_value_list(selected.iter().map(|layer| ui_value_text(&layer_base(layer).id)).collect::<UiAssemblyResult<Vec<_>>>()?)?),
        ])?;
        let (action, args) = drawing_play_action("patchLayers", Some(args))?;
        let swatch = ui::input(InputKind::Color).value(text(color)?).commit(text("swatch")?)
            .try_id(format!("{ROOT}.{}.swatch.{index}", field.key)).map_err(|_| error())?.try_label(format!("{name} {color}").as_str()).map_err(|_| error())?
            .try_on_with(Trigger::Commit, action, args.ok_or_else(error)?).map_err(|_| error())?.try_build().map_err(|_| error())?;
        row = row.try_child(swatch).map_err(|_| error())?;
    }
    row.try_build().map_err(|_| error())
}

/// 🧷️ One control row below an anchor.
enum NodeControl {
    Coordinates(&'static str, LabelText, [f64;2]),
    Join(usize, LabelText),
    Mode(&'static str, LabelText),
    Edit(&'static str, LabelText),
    Convert(&'static str, LabelText),
}

/// ⚓️ One anchor of a path as a windowed item: a panel holds few records, so the controls of an anchor exist only while its row is open.
pub fn node_row(windows: &TreeWindows<'_>, layer_id: &(impl std::fmt::Display + ?Sized), index: usize, segment: &PathSegment, join_target: Option<usize>, disabled: bool, open: bool, labels: &DrawingPlayLabels) -> UiAssemblyResult<BuiltNode> {
    let id = format!("{ROOT}.node.{index}");
    let mut controls = Vec::new();
    match segment {
        PathSegment::Move { to } | PathSegment::Line { to } | PathSegment::Arc { to, .. } => controls.push(NodeControl::Coordinates("anchor", labels.anchor, *to)),
        PathSegment::Quad { to, ctrl } => controls.extend([NodeControl::Coordinates("anchor", labels.anchor, *to), NodeControl::Coordinates("control1", labels.control_one, *ctrl)]),
        PathSegment::Cubic { to, ctrl1, ctrl2 } => controls.extend([NodeControl::Coordinates("anchor", labels.anchor, *to), NodeControl::Coordinates("control1", labels.control_one, *ctrl1), NodeControl::Coordinates("control2", labels.control_two, *ctrl2)]),
        PathSegment::Close => {}
    }
    if !disabled {
        if let Some(other) = join_target { controls.push(NodeControl::Join(other, labels.join_contour)); }
        if !matches!(segment, PathSegment::Close) {
            controls.extend([("corner",labels.node_corner),("smooth",labels.node_smooth),("symmetric",labels.node_symmetric)].map(|(mode,label)| NodeControl::Mode(mode,label)));
        }
        controls.extend([NodeControl::Edit("open", labels.open_contour), NodeControl::Edit("close", labels.close_contour)]);
        if !matches!(segment, PathSegment::Close) { controls.push(NodeControl::Edit("delete", labels.delete_node)); }
        if matches!(segment, PathSegment::Line { .. } | PathSegment::Quad { .. } | PathSegment::Cubic { .. } | PathSegment::Arc { .. }) { controls.push(NodeControl::Edit("split", labels.split_segment)); }
        if index == 0 { controls.push(NodeControl::Edit("reverse", labels.reverse_path)); }
        if !matches!(segment, PathSegment::Close) { controls.push(NodeControl::Edit("cut", labels.cut_anchor)); }
        if !matches!(segment, PathSegment::Move { .. } | PathSegment::Close) {
            if !matches!(segment, PathSegment::Line { .. }) { controls.push(NodeControl::Convert("line", labels.straighten_segment)); }
            if !matches!(segment, PathSegment::Cubic { .. }) { controls.push(NodeControl::Convert("cubic", labels.curve_segment)); }
        }
    }
    let item = ui::tree_item(ui::Label(text(&format!("{} {}", labels.anchor.as_str(), index + 1))?)).try_id(&id).map_err(|_| error())?;
    tree_window_item(windows, item, &id, open, &controls, |control| node_control(layer_id, &id, index, control, disabled))
}

fn node_control(layer_id: &(impl std::fmt::Display + ?Sized), id: &str, index: usize, control: &NodeControl, disabled: bool) -> UiAssemblyResult<BuiltNode> {
    let edit_row = |suffix: String, label: LabelText, fields: Vec<(&'static str, semio_plugin::UiValue)>| -> UiAssemblyResult<BuiltNode> {
        let args = ui_value_map([("edit", ui_value_map(fields)?), ("layerId", ui_value_text(layer_id)?)])?;
        semio_plugin::tree_item_with_action(format!("{id}.{suffix}"), ui::Label(text(label.as_str())?), None, drawing_play_action("editPath", Some(args))?)
    };
    match control {
        NodeControl::Coordinates(point, label, coordinates) => {
            let mut row = ui::tree_item(ui::Label(text(label.as_str())?)).try_id(format!("{id}.{point}")).map_err(|_| error())?;
            for (axis, value) in [("x", coordinates[0]), ("y", coordinates[1])] {
                let edit = ui_value_map([("axis", ui_value_text(axis)?), ("index", ui_value_number(index as f64)), ("kind", ui_value_text("coordinate")?), ("point", ui_value_text(point)?), ("value", ui_value_number(value))])?;
                let args = ui_value_map([("edit", edit), ("layerId", ui_value_text(layer_id)?)])?;
                let (action, args) = drawing_play_action("editPath", Some(args))?;
                let input = ui::input(InputKind::Number).value(text(&value.to_string())?).step(0.1).commit(text("blur")?).disabled(disabled)
                    .try_id(format!("{id}.{point}.{axis}")).map_err(|_| error())?.try_label(format!("{} {}", label.as_str(), axis.to_uppercase())).map_err(|_| error())?
                    .try_on_with(Trigger::Commit, action, args.ok_or_else(error)?).map_err(|_| error())?.try_build().map_err(|_| error())?;
                row = row.try_child(input).map_err(|_| error())?;
            }
            row.try_build().map_err(|_| error())
        }
        NodeControl::Join(other, label) => edit_row("join".into(), *label, vec![("kind",ui_value_text("join")?),("index",ui_value_number(index as f64)),("other",ui_value_number(*other as f64))]),
        NodeControl::Mode(mode, label) => edit_row(format!("mode.{mode}"), *label, vec![("kind",ui_value_text("node")?),("index",ui_value_number(index as f64)),("mode",ui_value_text(mode)?)]),
        NodeControl::Edit(kind, label) => {
            let mut fields = vec![("kind", ui_value_text(kind)?)];
            if *kind != "reverse" { fields.push(("index", ui_value_number(index as f64))); }
            if *kind == "split" || *kind == "cut" { fields.push(("t", ui_value_number(if *kind == "cut" { 1.0 } else { 0.5 }))); }
            edit_row((*kind).into(), *label, fields)
        }
        NodeControl::Convert(target, label) => edit_row(format!("convert.{target}"), *label, vec![("kind",ui_value_text("convert")?),("index",ui_value_number(index as f64)),("target",ui_value_text(target)?)]),
    }
}

fn polygon_row(layer_id:&(impl std::fmt::Display+?Sized),index:usize,point:[f64;2],disabled:bool,labels:&DrawingPlayLabels)->UiAssemblyResult<BuiltNode> {
    let id=format!("{ROOT}.polygon.{index}");
    let mut row=ui::tree_item(ui::Label(text(&format!("{} {}",labels.anchor.as_str(),index+1))?)).try_id(&id).map_err(|_|error())?;
    for (axis,field,value) in [("X","polygonX",point[0]),("Y","polygonY",point[1])] {
        let args=ui_value_map([("layerIds",ui_value_list([ui_value_text(layer_id)?])?),("field",ui_value_text(field)?),("index",ui_value_number(index as f64))])?;
        let (action,args)=drawing_play_action("patchLayers",Some(args))?;
        let input=ui::input(InputKind::Number).value(text(&value.to_string())?).step(0.1).commit(text("blur")?).disabled(disabled)
            .try_id(format!("{id}.{axis}")).map_err(|_|error())?.try_label(format!("{} {axis}",labels.anchor.as_str())).map_err(|_|error())?
            .try_on_with(Trigger::Commit,action,args.ok_or_else(error)?).map_err(|_|error())?.try_build().map_err(|_|error())?;
        row=row.try_child(input).map_err(|_|error())?;
    }
    row.try_build().map_err(|_|error())
}

/// 🎨️ The authored paint edited by a set of inspector controls.
#[derive(Clone,Copy,PartialEq,Eq)]
pub enum PaintSlot { Fill, Stroke }

impl PaintSlot {
    fn section(self) -> &'static str {
        match self { Self::Fill => "drawing-inspector.fill", Self::Stroke => "drawing-inspector.stroke.paint" }
    }
    fn command(self) -> &'static str {
        match self { Self::Fill => "editFill", Self::Stroke => "editStrokePaint" }
    }
    fn type_label(self, labels: &DrawingPlayLabels) -> LabelText {
        match self { Self::Fill => labels.fill_type, Self::Stroke => labels.stroke_paint_type }
    }
}

fn paint_input(slot: PaintSlot, layer_id: &(impl std::fmt::Display + ?Sized), id: &str, label: &str, kind: InputKind, value: &str, edit: semio_plugin::UiValue, disabled: bool) -> UiAssemblyResult<BuiltNode> {
    let args = ui_value_map([("layerId",ui_value_text(layer_id)?),("edit",edit)])?;
    let (action,args) = drawing_play_action(slot.command(),Some(args))?;
    let mut input = ui::input(kind).value(text(value)?).disabled(disabled).commit(text("blur")?)
        .try_id(id).map_err(|_| error())?.try_label(label).map_err(|_| error())?;
    if kind == InputKind::Number { input = input.step(0.01); }
    input.try_on_with(Trigger::Commit,action,args.ok_or_else(error)?).map_err(|_| error())?.try_build().map_err(|_| error())
}

pub fn paint_controls(slot: PaintSlot, layer_id: &(impl std::fmt::Display + ?Sized), fill: Option<&FillStyle>, disabled: bool, labels: &DrawingPlayLabels) -> UiAssemblyResult<BuiltNode> {
    let section = slot.section();
    let type_label = slot.type_label(labels);
    let kind = match fill { None => "none",Some(FillStyle::Solid { .. }) => "solid",Some(FillStyle::LinearGradient { .. }) => "linearGradient",Some(FillStyle::RadialGradient { .. }) => "radialGradient",Some(FillStyle::ConicGradient { .. }) => "conicGradient",Some(FillStyle::Pattern { .. }) => "pattern" };
    let args = ui_value_map([("layerId",ui_value_text(layer_id)?),("edit",ui_value_map([("kind",ui_value_text("type")?),("value",ui_value_text(kind)?)])?)])?;
    let (action,args) = drawing_play_action(slot.command(),Some(args))?;
    let mut select = ui::select(text(kind)?).disabled(disabled).try_id(format!("{section}.type")).map_err(|_| error())?.try_label(type_label.as_str()).map_err(|_| error())?;
    for (value,label) in (slot == PaintSlot::Fill).then_some(("none",labels.fill_none)).into_iter().chain([("solid",labels.fill_solid),("linearGradient",labels.fill_linear),("radialGradient",labels.fill_radial),("conicGradient",labels.fill_conic)]).chain((kind=="pattern").then_some(("pattern",labels.fill_pattern))) { select = select.try_item(text(value)?,ui::Label(text(label.as_str())?)).map_err(|_| error())?; }
    let select = select.try_on_with(Trigger::Change,action,args.ok_or_else(error)?).map_err(|_| error())?.try_build().map_err(|_| error())?;
    let mut row = ui::tree_item(ui::Label(text(type_label.as_str())?)).default_open(true).try_id(format!("{section}.controls")).map_err(|_| error())?.try_child(select).map_err(|_| error())?;
    let coordinates = match fill {
        Some(FillStyle::LinearGradient { x1,y1,x2,y2,.. }) => vec![("x1",*x1,labels.gradient_start_x),("y1",*y1,labels.gradient_start_y),("x2",*x2,labels.gradient_end_x),("y2",*y2,labels.gradient_end_y)],
        Some(FillStyle::RadialGradient { cx,cy,r,.. }) => vec![("cx",*cx,labels.gradient_center_x),("cy",*cy,labels.gradient_center_y),("r",*r,labels.gradient_radius)],
        Some(FillStyle::ConicGradient { cx,cy,angle,.. }) => vec![("cx",*cx,labels.gradient_center_x),("cy",*cy,labels.gradient_center_y),("angle",*angle,labels.gradient_angle)],
        Some(FillStyle::Pattern { width,height,.. }) => vec![("width",*width,labels.width),("height",*height,labels.height)],
        _ => Vec::new(),
    };
    for (axis,value,label) in coordinates {
        let edit = ui_value_map([("kind",ui_value_text("coordinate")?),("axis",ui_value_text(axis)?),("value",ui_value_number(value))])?;
        let field = ui::tree_item(ui::Label(text(label.as_str())?)).try_id(format!("{section}.{axis}.row")).map_err(|_| error())?
            .try_child(paint_input(slot,layer_id,&format!("{section}.{axis}"),label.as_str(),InputKind::Number,&value.to_string(),edit,disabled)?).map_err(|_| error())?
            .try_build().map_err(|_| error())?;
        row = row.try_child(field).map_err(|_| error())?;
    }
    let opacity_control = match fill {
        Some(FillStyle::Solid { color }) => Some((color[3], labels.opacity.as_str().to_owned())),
        Some(FillStyle::Pattern { opacity, .. }) => {
            let paint = match slot { PaintSlot::Fill => labels.fill_pattern, PaintSlot::Stroke => labels.stroke_pattern };
            Some((opacity.unwrap_or(1.0), format!("{}, {}", paint.as_str(), labels.opacity.as_str())))
        }
        _ => None,
    };
    if let Some((opacity, label)) = opacity_control {
        let edit = ui_value_map([("kind",ui_value_text("alpha")?),("value",ui_value_number(opacity))])?;
        row = row.try_child(paint_input(slot,layer_id,&format!("{section}.alpha"),&label,InputKind::Number,&opacity.to_string(),edit,disabled)?).map_err(|_| error())?;
    }
    if let Some(fill) = fill {
        let stops = semio_s_artifact_draw_drawing_model::fill::stops(fill);
        if !disabled && !stops.is_empty() && stops.len() < 64 {
            let offset = (1..stops.len()).max_by(|a,b| (stops[*a].offset-stops[*a-1].offset).total_cmp(&(stops[*b].offset-stops[*b-1].offset))).map_or(0.5,|index| (stops[index-1].offset+stops[index].offset)/2.0);
            let args = ui_value_map([("layerId",ui_value_text(layer_id)?),("edit",ui_value_map([("kind",ui_value_text("addStop")?),("offset",ui_value_number(offset))])?)])?;
            row = row.try_child(semio_plugin::tree_item_with_action(format!("{section}.add"),ui::Label(text(labels.add_stop.as_str())?),None,drawing_play_action(slot.command(),Some(args))?)?).map_err(|_| error())?;
        }
    }
    row.try_build().map_err(|_| error())
}

pub fn stop_row(slot: PaintSlot, layer_id: &(impl std::fmt::Display + ?Sized), index: usize, stop: &semio_s_artifact_draw_drawing_model::GradientStop, removable: bool, disabled: bool, labels: &DrawingPlayLabels) -> UiAssemblyResult<BuiltNode> {
    let id = format!("{}.stop.{index}", slot.section());
    let color_label = match slot { PaintSlot::Fill => labels.fill, PaintSlot::Stroke => labels.stroke_color };
    let group = match slot { PaintSlot::Fill => labels.gradient_stops, PaintSlot::Stroke => labels.stroke_gradient_stops };
    let stop_label = format!("{}, {} {}", group.as_str(), labels.gradient_stop.as_str(), index + 1);
    let mut row = ui::tree_item(ui::Label(text(&format!("{} {}",labels.gradient_stop.as_str(),index+1))?)).default_open(true).try_id(&id).map_err(|_| error())?;
    for (kind,label,input,value) in [("color",color_label,InputKind::Color,color_text(stop.color)?),("alpha",labels.opacity,InputKind::Number,stop.color[3].to_string()),("offset",labels.stop_position,InputKind::Number,stop.offset.to_string())] {
        let value_arg = if input == InputKind::Color { ui_value_list(stop.color.into_iter().map(ui_value_number))? } else { ui_value_number(if kind == "alpha" { stop.color[3] } else { stop.offset }) };
        let edit = ui_value_map([("kind",ui_value_text(kind)?),("index",ui_value_number(index as f64)),("value",value_arg)])?;
        let name = format!("{stop_label}, {}", label.as_str());
        let control = paint_input(slot,layer_id,&format!("{id}.{kind}"),&name,input,&value,edit,disabled)?;
        if kind == "color" {
            row = row.try_child(control).map_err(|_| error())?;
        } else {
            let field = ui::tree_item(ui::Label(text(label.as_str())?)).try_id(format!("{id}.{kind}.row")).map_err(|_| error())?
                .try_child(control).map_err(|_| error())?.try_build().map_err(|_| error())?;
            row = row.try_child(field).map_err(|_| error())?;
        }
    }
    if removable && !disabled {
        let args = ui_value_map([("layerId",ui_value_text(layer_id)?),("edit",ui_value_map([("kind",ui_value_text("removeStop")?),("index",ui_value_number(index as f64))])?)])?;
        row = row.try_child(semio_plugin::tree_item_with_action(format!("{id}.remove"),ui::Label(text(&format!("{stop_label}, {}", labels.remove_stop.as_str()))?),None,drawing_play_action(slot.command(),Some(args))?)?).map_err(|_| error())?;
    }
    row.try_build().map_err(|_| error())
}

/// 🖼️ With nothing selected: the artboard's width and height, the fit to the drawing, and the commands that release hidden or locked layers.
fn artboard_section(document: &DrawingSnapshot, texts: &std::collections::BTreeMap<String,[f64;4]>, labels: &DrawingPlayLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let (width, height) = semio_s_artifact_draw_drawing_geometry::resolve_drawing_artboard_measured(document, texts).map_or((1024.0, 1024.0), |artboard| (artboard.width, artboard.height));
    let rows = [Some(("width", labels.width, width)), Some(("height", labels.height, height)), None];
    PanelTreeBuilder::new(ROOT)?.window_section(windows, "drawing-inspector.artboard", Some(ui::Label(text(labels.artboard.as_str())?)), true, &rows, |row| {
        let Some((dimension, label, value)) = row else {
            return semio_plugin::tree_item_with_action("drawing-inspector.artboard.fit", ui::Label(text(labels.fit_artboard_to_drawing.as_str())?), None, drawing_play_action("fitArtboardToDrawing", None)?);
        };
        let id = format!("drawing-inspector.artboard.{dimension}");
        let args = ui_value_map([("dimension", ui_value_text(dimension)?)])?;
        let (action, mut args) = drawing_play_action("setArtboardSize", Some(args))?;
        let control = ui::input(InputKind::Number).value(text(&value.to_string())?).min(1.0).max(1_000_000.0).step(1.0).commit(text("blur")?)
            .try_id(id.as_str()).map_err(|_| error())?.try_label(label.as_str()).map_err(|_| error())?
            .try_on_with(Trigger::Commit, action, args.take().ok_or_else(error)?).map_err(|_| error())?.try_build().map_err(|_| error())?;
        ui::tree_item(ui::Label(text(label.as_str())?)).try_id(format!("{id}.row")).map_err(|_| error())?.try_child(control).map_err(|_| error())?.try_build().map_err(|_| error())
    })?.window_section(windows, "drawing-inspector.arrange", Some(ui::Label(text(labels.arrange.as_str())?)), true, &[("unlockAll", labels.unlock_all), ("showAll", labels.show_all)], |(operation, label)| {
        let args = ui_value_map([("operation", ui_value_text(operation)?)])?;
        semio_plugin::tree_item_with_action(format!("{ROOT}.{operation}"), ui::Label(text(label.as_str())?), None, drawing_play_action("editSelection", Some(args))?)
    })?.window_section(windows, "drawing-inspector.find", Some(ui::Label(text(labels.find_layers.as_str())?)), true, &[()], |_| transform_section::find_row(labels))?.build()
}

pub fn render(document: &DrawingSnapshot, ids: &[String], labels: &DrawingPlayLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    render_with_points(document, ids, &[], labels, windows)
}

/// 📍️ The inspector for a layer selection whose selected path anchors add the scissors.
pub fn render_with_points(document: &DrawingSnapshot, ids: &[String], point_ids: &[String], labels: &DrawingPlayLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    render_with_preview(document, ids, point_ids, &[], None, &Default::default(), None, labels, windows)
}

/// 👻️ The path-operation preview the inspector currently shows the parameters of.
pub struct PathPreview<'a> {
    pub operation: &'a str,
    pub distance: f64,
    pub join: &'a str,
}

fn action_row(id: &str, label: LabelText, action: &str, args: Option<semio_plugin::UiValue>) -> UiAssemblyResult<BuiltNode> {
    semio_plugin::tree_item_with_action(format!("{ROOT}.{id}"), ui::Label(text(label.as_str())?), None, drawing_play_action(action, args)?)
}

/// 🎚️ A section shows tree items only, so a control of a plain section rides in its own row.
fn control_row(id: &str, label: LabelText, control: BuiltNode) -> UiAssemblyResult<BuiltNode> {
    ui::tree_item(ui::Label(text(label.as_str())?)).try_id(format!("{ROOT}.{id}.row")).map_err(|_|error())?.try_child(control).map_err(|_|error())?.try_build().map_err(|_|error())
}

/// 📏️ Distance and corners preview the offset as they change, the distance field as a continuous press that Escape aborts;
/// only the apply row edits the document.
fn offset_items(preview: Option<&PathPreview<'_>>, labels: &DrawingPlayLabels) -> UiAssemblyResult<semio_plugin::UiFixedList<BuiltNode>> {
    let offset = preview.filter(|preview| preview.operation == "offset");
    let distance = offset.map_or(10.0, |preview| preview.distance);
    let join = offset.map_or("miter", |preview| preview.join);
    let previewing = || -> UiAssemblyResult<_> { drawing_play_action("previewPathOperation", Some(ui_value_map([("operation", ui_value_text("offset")?)])?)) };
    let mut items = semio_plugin::UiFixedList::<BuiltNode>::default();
    let (action, mut args) = previewing()?;
    let input = ui::input(InputKind::Number).value(text(&distance.to_string())?).min(-1_000_000.0).max(1_000_000.0).step(1.0)
        .try_id("drawing-inspector.offset.distance").map_err(|_|error())?.try_label(labels.offset_distance.as_str()).map_err(|_|error())?
        .try_on_with(Trigger::Change, action, args.take().ok_or_else(error)?).map_err(|_|error())?.try_build().map_err(|_|error())?;
    items.try_push(control_row("offset.distance", labels.offset_distance, input)?).map_err(|_|error())?;
    let (action, mut args) = previewing()?;
    let mut corners = ui::select(text(join)?).try_id("drawing-inspector.offset.join").map_err(|_|error())?.try_label(labels.offset_corners.as_str()).map_err(|_|error())?;
    for (value, label) in [("miter", labels.join_miter), ("round", labels.stroke_round), ("bevel", labels.join_bevel)] {
        corners = corners.try_item(text(value)?, ui::Label(text(label.as_str())?)).map_err(|_|error())?;
    }
    let corners = corners.try_on_with(Trigger::Change, action, args.take().ok_or_else(error)?).map_err(|_|error())?.try_build().map_err(|_|error())?;
    items.try_push(control_row("offset.join", labels.offset_corners, corners)?).map_err(|_|error())?;
    let apply = ui_value_map([("distance", ui_value_number(distance)), ("join", ui_value_text(join)?)])?;
    items.try_push(action_row("offset.apply", labels.offset_apply, "offsetPath", Some(apply))?).map_err(|_|error())?;
    if offset.is_some() { items.try_push(action_row("offset.cancel", labels.preview_cancel, "canvasEscape", None)?).map_err(|_|error())?; }
    Ok(items)
}

/// 📉️ The tolerance previews the simplified outline as it changes; only the apply row edits the document.
fn simplify_items(preview: Option<&PathPreview<'_>>, labels: &DrawingPlayLabels, disabled: bool) -> UiAssemblyResult<semio_plugin::UiFixedList<BuiltNode>> {
    let simplify = preview.filter(|preview| preview.operation == "simplify");
    let tolerance = simplify.map_or(1.0, |preview| preview.distance);
    let (action, mut args) = drawing_play_action("previewPathOperation", Some(ui_value_map([("operation", ui_value_text("simplify")?)])?))?;
    let input = ui::input(InputKind::Number).value(text(&tolerance.to_string())?).min(0.000001).max(1_000_000.0).step(0.1).commit(text("blur")?).disabled(disabled)
        .try_id("drawing-inspector.path.simplify").map_err(|_|error())?.try_label(labels.simplify_tolerance.as_str()).map_err(|_|error())?
        .try_on_with(Trigger::Commit, action, args.take().ok_or_else(error)?).map_err(|_|error())?.try_build().map_err(|_|error())?;
    let mut items = semio_plugin::UiFixedList::<BuiltNode>::default();
    items.try_push(control_row("path.simplify", labels.simplify_tolerance, input)?).map_err(|_|error())?;
    if !disabled {
        items.try_push(action_row("path.simplify.apply", labels.simplify, "simplifyPaths", Some(ui_value_map([("tolerance", ui_value_number(tolerance))])?))?).map_err(|_|error())?;
    }
    if simplify.is_some() { items.try_push(action_row("path.simplify.cancel", labels.preview_cancel, "canvasEscape", None)?).map_err(|_|error())?; }
    Ok(items)
}

/// 🔀️ Each operation previews first; the apply row combines the previewed one.
fn boolean_items(preview: Option<&PathPreview<'_>>, labels: &DrawingPlayLabels) -> UiAssemblyResult<semio_plugin::UiFixedList<BuiltNode>> {
    let mut items = semio_plugin::UiFixedList::<BuiltNode>::default();
    for (operation, label) in [("union", labels.boolean_union), ("difference", labels.boolean_subtract), ("intersection", labels.boolean_intersect), ("xor", labels.boolean_exclude)] {
        let args = ui_value_map([("operation", ui_value_text(operation)?)])?;
        items.try_push(action_row(&format!("boolean.{operation}"), label, "previewPathOperation", Some(args))?).map_err(|_|error())?;
    }
    if let Some(preview) = preview.filter(|preview| ["union", "difference", "intersection", "xor"].contains(&preview.operation)) {
        let args = ui_value_map([("operation", ui_value_text(preview.operation)?)])?;
        items.try_push(action_row("boolean.apply", labels.boolean_apply, "combineBoolean", Some(args))?).map_err(|_|error())?;
        items.try_push(action_row("boolean.cancel", labels.preview_cancel, "canvasEscape", None)?).map_err(|_|error())?;
    }
    Ok(items)
}

/// 🧱️ The windowed sections this selection shows, top to bottom, each with the records one of its rows costs.
fn section_floors(selected: &[&DrawingLayerNode], pattern_available: bool, gradient_target_available: bool) -> Vec<(&'static str, usize)> {
    let mut floors = vec![(ROOT, 2), (transform_section::SECTION, 2)];
    let only = match selected { [only] => Some(*only), _ => None };
    match only {
        Some(DrawingLayerNode::Path(_)) => floors.push(("drawing-inspector.nodes", 1)),
        Some(DrawingLayerNode::Text(_)) => floors.push(("drawing-inspector.text", 2)),
        _ => {}
    }
    floors.push(("drawing-inspector.fill", 3));
    if pattern_available { floors.push((pattern::FILL_SECTION, 3)); }
    if only.is_some_and(|only| layer_base(only).attributes.fill.as_ref().is_some_and(|fill| !semio_s_artifact_draw_drawing_model::fill::stops(fill).is_empty())) { floors.push(("drawing-inspector.fill.stops", 6)); }
    floors.push(("drawing-inspector.stroke", 2));
    if let Some(stroke) = only.and_then(|only| layer_base(only).attributes.stroke.as_ref()) {
        floors.push((PaintSlot::Stroke.section(), 3));
        if stroke.paint.as_ref().is_some_and(|paint| !semio_s_artifact_draw_drawing_model::fill::stops(paint).is_empty()) {
            floors.push(("drawing-inspector.stroke.paint.stops", 6));
        }
        if pattern_available { floors.push((pattern::STROKE_SECTION, 3)); }
    }
    if gradient_target_available { floors.push(("drawing-inspector.gradient-target", 2)); }
    floors.extend([("drawing-inspector.effects", 2), ("drawing-inspector.geometry", 2)]);
    match only {
        Some(DrawingLayerNode::Image(_)) => floors.push(("drawing-inspector.image", 1)),
        Some(DrawingLayerNode::Shape(shape)) if shape.shape_kind.eq_str("polygon") => floors.push(("drawing-inspector.polygon", 3)),
        _ => {}
    }
    floors.extend([("drawing-inspector.path-operations", 1), (transform_section::ALIGN, 1), ("drawing-inspector.arrange", 1)]);
    floors
}

/// 🗂️ The inspector section a layer field belongs to.
fn field_section(key: &str) -> &'static str {
    match key {
        "name" | "visible" | "locked" => ROOT,
        "opacity" | "blendMode" | "layerBlur" | "maskMode" | "isolation" => "drawing-inspector.effects",
        "fillColor" | "fillRule" | "fillEnabled" => "drawing-inspector.fill",
        key if key.starts_with("shadow") => "drawing-inspector.effects",
        key if key.starts_with("stroke") => "drawing-inspector.stroke",
        key if key.starts_with("text") || key == "fontFamily" => "drawing-inspector.text",
        _ => "drawing-inspector.geometry",
    }
}

const STROKE_ORDER: [&str; 11] = ["strokeColor", "strokeWidth", "strokeEnabled", "strokeDash", "strokeCap", "strokeJoin", "strokeAlign", "strokeStartArrow", "strokeEndArrow", "strokeMiterLimit", "strokeDashOffset"];

/// 🪣️ One row of the fill section.
enum FillRow<'a> {
    Field(&'a Field),
    Controls,
}

/// 🖼️ Projects a thumbnail supplied by the exact published scene.
pub enum PatternPreviewPresentation {
    Pending,
    Unavailable,
    Ready(BuiltNode),
}

/// 🔎️ Supplies the image or its lifecycle status for a visible picker row.
pub type PatternPreview<'a> = dyn Fn(usize, &semio_framework_value::paged::PagedUtf8<{ usize::MAX }>, &str, ui::Label) -> UiAssemblyResult<PatternPreviewPresentation> + 'a;

/// 👻️ [`render_with_points`] while a path-operation preview is on the canvas.
pub fn render_with_preview(document: &DrawingSnapshot, ids: &[String], point_ids: &[String], settings: &[String], preview: Option<&PathPreview<'_>>, texts: &std::collections::BTreeMap<String,[f64;4]>, pattern_preview: Option<&PatternPreview<'_>>, labels: &DrawingPlayLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let selected = selected_drawing_layers(document, ids);
    let Some(first) = selected.first() else { return artboard_section(document, texts, labels, windows) };
    let all_fields = selected.iter().map(|layer|fields(document,layer,labels)).collect::<UiAssemblyResult<Vec<_>>>()?;
    let rows = fields(document, first, labels)?.into_iter().filter(|field| all_fields.iter().all(|fields| fields.iter().any(|other| other.key == field.key))).collect::<Vec<_>>();
    let swatches=semio_s_artifact_draw_drawing_model::fill::swatches::document_swatches(&document.layers);
    let eligibility=selection_actions::SelectionActionEligibility::from_selection(document,&selected,ids);
    let mut actions = vec![("group", labels.group), ("duplicate", labels.duplicate), ("delete", labels.delete), ("bringForward", labels.bring_forward), ("sendBackward", labels.send_backward), ("bringToFront", labels.bring_front), ("sendToBack", labels.send_back), ("alignLeft", labels.align_left), ("alignCenter", labels.contour_centre), ("alignRight", labels.align_right), ("alignTop", labels.align_top), ("alignMiddle", labels.align_middle), ("alignBottom", labels.align_bottom), ("distributeHorizontal", labels.distribute_horizontal), ("distributeVertical", labels.distribute_vertical), ("flipHorizontal", labels.flip_horizontal), ("flipVertical", labels.flip_vertical), ("rotateLeft90", labels.rotate_left), ("rotateRight90", labels.rotate_right), ("lock", labels.lock), ("hide", labels.hide), ("invertSelection", labels.invert_selection), ("unlockAll", labels.unlock_all), ("showAll", labels.show_all)];
    if eligibility.allows("ungroup") {actions.insert(1,("ungroup",labels.ungroup));}
    if eligibility.allows("toPath") {actions.insert(0,("toPath",labels.convert_to_path));}
    actions.extend([("joinPaths",labels.join_paths),("combinePaths",labels.make_compound),("releaseCompound",labels.release_compound)]);
    if point_ids.iter().any(|id|crate::points::parse_point_id(id).is_some_and(|point|point.point==semio_s_artifact_draw_drawing_geometry::editing::PathPoint::Anchor)) {actions.push(("cutPath",labels.cut_path));}
    actions.extend([("attachTextToPath",labels.attach_text_to_path),("detachTextFromPath",labels.detach_text_from_path)]);
    actions.retain(|(operation,_)|eligibility.allows(operation));
    let pattern_available = selected.len() == 1 && !document.assets.is_empty()
        && !semio_s_artifact_draw_drawing_model::drawing_layer_is_locked(document, &layer_base(first).id);
    let gradient_target_available = selected.len() == 1
        && [DrawingPaintSlot::Fill, DrawingPaintSlot::Stroke].into_iter().any(|slot| slot.paint(&layer_base(first).attributes).is_some_and(|paint| !semio_s_artifact_draw_drawing_model::fill::stops(paint).is_empty()));
    windows.hold_first_rows(&section_floors(&selected, pattern_available, gradient_target_available));
    let panel = transform_section::panel(document, ids, &selected, &eligibility, settings, texts, labels);
    let mut tree = PanelTreeBuilder::new(ROOT)?;
    let shown = |section: &str| rows.iter().filter(|field| field_section(field.key) == section).collect::<Vec<_>>();
    let field = |field: &&Field| {
        let mixed = all_fields.iter().any(|fields| fields.iter().any(|other| other.key == field.key && other.value != field.value));
        field_row(document, field, &selected, mixed, &swatches, labels)
    };
    let layer_label = format!("{} · {}", labels.layer.as_str(), selected.len());
    tree = tree.window_section(windows, ROOT, Some(ui::Label(text(&layer_label)?)), true, &shown(ROOT), field)?;
    tree = panel.geometry(tree, windows, labels)?;
    if selected.len() == 1 {
        if let DrawingLayerNode::Path(path) = first {
            let mut joins = vec![None;path.segments.len()];
            let mut closed = false;
            for (index,segment) in path.segments.iter().enumerate().rev() {
                if matches!(segment,PathSegment::Close) { closed=true; }
                if matches!(segment,PathSegment::Move { .. }) {
                    if index>0 && !closed && !matches!(path.segments[index-1],PathSegment::Close) { joins[index-1]=Some(index); }
                    closed=false;
                }
            }
            let picked = point_ids.iter().filter_map(|id|crate::points::parse_point_id(id)).filter(|point|path.base.id.eq_str(point.layer_id)).map(|point|point.index).collect::<Vec<_>>();
            let nodes = path.segments.iter().enumerate().collect::<Vec<_>>();
            let disabled = semio_s_artifact_draw_drawing_model::drawing_layer_is_locked(document, &path.base.id);
            tree = tree.window_section(windows, "drawing-inspector.nodes", Some(ui::Label(text(labels.nodes.as_str())?)), true, &nodes, |(index, segment)| node_row(windows, &path.base.id, *index, segment, joins[*index], disabled, picked.contains(index), labels))?;
        }
    }
    let typed = shown("drawing-inspector.text");
    if !typed.is_empty() { tree = tree.window_section(windows, "drawing-inspector.text", Some(ui::Label(text(labels.kind_text.as_str())?)), true, &typed, field)?; }
    let filled = shown("drawing-inspector.fill");
    let mut fills = filled.iter().map(|field| FillRow::Field(field)).collect::<Vec<_>>();
    if selected.len() == 1 {
        let at = if matches!(layer_base(first).attributes.fill, None | Some(FillStyle::Solid { .. })) { fills.len().min(1) } else { 0 };
        fills.insert(at, FillRow::Controls);
    }
    if !fills.is_empty() {
        let base = layer_base(first);
        let disabled = semio_s_artifact_draw_drawing_model::drawing_layer_is_locked(document,&base.id);
        tree = tree.window_section(windows,"drawing-inspector.fill",Some(ui::Label(text(labels.fill.as_str())?)),true,&fills,|row| match row {
            FillRow::Field(entry) => field(entry),
            FillRow::Controls => paint_controls(PaintSlot::Fill,&base.id,base.attributes.fill.as_ref(),disabled,labels),
        })?;
    }
    if selected.len() == 1 {
        let base = layer_base(first);
        let disabled = semio_s_artifact_draw_drawing_model::drawing_layer_is_locked(document,&base.id);
        if let Some(fill) = base.attributes.fill.as_ref() {
            let stops = semio_s_artifact_draw_drawing_model::fill::stops(fill);
            let rows = stops.iter().enumerate().collect::<Vec<_>>();
            if !rows.is_empty() { tree = tree.window_section(windows,"drawing-inspector.fill.stops",Some(ui::Label(text(labels.gradient_stops.as_str())?)),true,&rows,|(index,stop)| stop_row(PaintSlot::Fill,&base.id,*index,stop,stops.len()>2,disabled,labels))?; }
        }
    }
    if pattern_available {
        let base = layer_base(first);
        tree = pattern::pattern_section(tree, PaintSlot::Fill, document, &base.id, base.attributes.fill.as_ref(), pattern_preview, labels, windows)?;
    }
    let mut stroked = shown("drawing-inspector.stroke");
    let stroke = if let [only] = selected.as_slice() { layer_base(only).attributes.stroke.as_ref() } else { None };
    let enable_first = selected.len() == 1 && stroke.is_none();
    stroked.sort_by_key(|field| (enable_first && field.key != "strokeEnabled", STROKE_ORDER.iter().position(|key| *key == field.key)));
    if stroke.is_some_and(|stroke| stroke.paint.is_some()) {
        stroked.retain(|field| field.key != "strokeColor");
    }
    if !stroked.is_empty() {
        tree = tree.window_section(windows, "drawing-inspector.stroke", Some(ui::Label(text(labels.stroke_section.as_str())?)), true, &stroked, field)?;
    }
    if let Some(stroke) = stroke {
        let base = layer_base(first);
        let disabled = semio_s_artifact_draw_drawing_model::drawing_layer_is_locked(document, &base.id);
        let solid = FillStyle::Solid { color: stroke.color };
        let paint = stroke.paint.as_ref().unwrap_or(&solid);
        let slot = PaintSlot::Stroke;
        tree = tree.window_section(windows, slot.section(), Some(ui::Label(text(labels.stroke_paint.as_str())?)), true, &[paint], |paint| paint_controls(slot, &base.id, Some(*paint), disabled, labels))?;
        let stops = semio_s_artifact_draw_drawing_model::fill::stops(paint);
        if !stops.is_empty() {
            tree = tree.window_indexed_section(windows, "drawing-inspector.stroke.paint.stops", Some(ui::Label(text(labels.stroke_gradient_stops.as_str())?)), true, stops.len(), |index| {
                stop_row(slot, &base.id, index, stops.get(index).ok_or_else(error)?, stops.len() > 2, disabled, labels)
            })?;
        }
        if pattern_available {
            tree = pattern::pattern_section(tree, slot, document, &base.id, Some(paint), pattern_preview, labels, windows)?;
        }
    }
    if gradient_target_available {
        let slot = DrawingPaintSlot::from_options(settings);
        tree = tree.window_section(windows, "drawing-inspector.gradient-target", None, true, &[slot], |slot| {
            let args = ui_value_map([("operation", ui_value_text("option")?)])?;
            let (action, args) = drawing_play_action("editSelection", Some(args))?;
            let disabled = semio_s_artifact_draw_drawing_model::drawing_layer_is_locked(document, &layer_base(first).id);
            let name = labels.canvas_gradient_handles.as_str();
            let input = ui::select(text(slot.option_id())?)
                .try_id("drawing-inspector.gradient-target.input").map_err(|_| error())?
                .try_label(name).map_err(|_| error())?.disabled(disabled)
                .try_item(text(DrawingPaintSlot::Fill.option_id())?, ui::Label(text(labels.fill.as_str())?)).map_err(|_| error())?
                .try_item(text(DrawingPaintSlot::Stroke.option_id())?, ui::Label(text(labels.stroke_section.as_str())?)).map_err(|_| error())?
                .try_on_with(Trigger::Change, action, args.ok_or_else(error)?).map_err(|_| error())?
                .try_build().map_err(|_| error())?;
            ui::tree_item(ui::Label(text(name)?)).try_id("drawing-inspector.gradient-target.row").map_err(|_| error())?
                .try_child(input).map_err(|_| error())?.try_build().map_err(|_| error())
        })?;
    }
    for (section, label, entries) in [("drawing-inspector.effects", labels.appearance, shown("drawing-inspector.effects")), ("drawing-inspector.geometry", labels.geometry_section, shown("drawing-inspector.geometry"))] {
        let repeated = section == "drawing-inspector.geometry" && selected.iter().all(|layer| matches!(layer, DrawingLayerNode::Shape(shape) if !shape.shape_kind.eq_str("line")));
        if !entries.is_empty() { tree = tree.window_section(windows, section, Some(ui::Label(text(label.as_str())?)), !repeated, &entries, field)?; }
    }
    if selected.len() == 1 {
        let base = layer_base(first);
        let disabled = semio_s_artifact_draw_drawing_model::drawing_layer_is_locked(document,&base.id);
        if matches!(first,DrawingLayerNode::Image(_))&&!disabled {
            let image_actions=[("canvasCrop",labels.image_crop_canvas),("imageFill",labels.image_fill),("imageReset",labels.image_reset),("imageProportions",labels.image_proportions)];
            tree=tree.window_section(windows,"drawing-inspector.image",Some(ui::Label(text(labels.image_size.as_str())?)),true,&image_actions,|(field,label)| {
                let args=ui_value_map([("field",ui_value_text(field)?),("value",ui_value_text("true")?),("layerIds",ui_value_list([ui_value_text(&base.id)?])?)])?;
                let action=if *field=="canvasCrop" {drawing_play_action("canvasCommitDraft",None)?} else {drawing_play_action("patchLayers", Some(args))?};
                semio_plugin::tree_item_with_action(format!("{ROOT}.{field}"), ui::Label(text(label.as_str())?), None, action)
            })?;
        }
        if let DrawingLayerNode::Shape(shape)=first {
            if shape.shape_kind.eq_str("polygon") {
                if let Some(polygon)=&shape.polygon {
                    tree=tree.window_indexed_section(windows,"drawing-inspector.polygon",Some(ui::Label(text(labels.polygon_points.as_str())?)),true,polygon.points.len(),|index|polygon_row(&shape.base.id,index,polygon.points[index],disabled,labels))?;
                }
            }
        }
    }
    let region_actions = [("outlineStroke",labels.outline_stroke),("flattenBoolean",labels.flatten_boolean)].into_iter().filter(|(command,_)|eligibility.allows(command)).collect::<Vec<_>>();
    if !region_actions.is_empty() {
        tree = tree.window_section(windows,"drawing-inspector.path-operations",Some(ui::Label(text(labels.path_operations.as_str())?)),true,&region_actions,|(command,label)| semio_plugin::tree_item_with_action(format!("{ROOT}.{command}"), ui::Label(text(label.as_str())?), None, drawing_play_action(command, None)?))?;
    }
    if eligibility.allows("offsetPath") {
        tree=tree.section("drawing-inspector.offset",Some(ui::Label(text(labels.offset_path.as_str())?)),true,offset_items(preview,labels)?)?;
    }
    if eligibility.allows("combineBoolean") {
        tree=tree.section("drawing-inspector.boolean",Some(ui::Label(text(labels.boolean_preview.as_str())?)),true,boolean_items(preview,labels)?)?;
    }
    let paths = selected.iter().filter(|layer| matches!(layer, DrawingLayerNode::Path(_))).collect::<Vec<_>>();
    if !paths.is_empty() {
        let disabled = paths.iter().all(|layer| semio_s_artifact_draw_drawing_model::drawing_layer_is_locked(document,&layer_base(layer).id));
        tree=tree.section("drawing-inspector.path",Some(ui::Label(text(labels.simplify.as_str())?)),true,simplify_items(preview,labels,disabled)?)?;
    }
    let anchors = point_ids.iter().filter(|id|crate::points::parse_point_id(id).is_some_and(|point|point.point==semio_s_artifact_draw_drawing_geometry::editing::PathPoint::Anchor)).count();
    if let Some(DrawingLayerNode::Path(path)) = paths.first().copied().copied().filter(|_| anchors > 1) {
        let modes = [("corner",labels.node_corner),("smooth",labels.node_smooth),("symmetric",labels.node_symmetric)];
        tree = tree.window_section(windows,"drawing-inspector.node-selection",Some(ui::Label(text(&format!("{} · {anchors}",labels.nodes.as_str()))?)),true,&modes,|(mode,label)| {
            let edit=ui_value_map([("indices",ui_value_list(Vec::new())?),("kind",ui_value_text("nodes")?),("mode",ui_value_text(mode)?)])?;
            let args=ui_value_map([("edit",edit),("layerId",ui_value_text(&path.base.id)?)])?;
            semio_plugin::tree_item_with_action(format!("{ROOT}.node-selection.{mode}"),ui::Label(text(label.as_str())?),None,drawing_play_action("editPath",Some(args))?)
        })?;
    }
    tree = panel.align(tree, windows, labels)?;
    tree = tree.window_section(windows, "drawing-inspector.arrange", Some(ui::Label(text(labels.arrange.as_str())?)), true, &actions, |(operation, label)| {
        let args = ui_value_map([("operation", ui_value_text(operation)?)])?;
        semio_plugin::tree_item_with_action(format!("{ROOT}.{operation}"), ui::Label(text(label.as_str())?), None, drawing_play_action("editSelection", Some(args))?)
    })?;
    tree = panel.preferences(tree, windows, labels)?;
    tree.build()
}

                                                                                                           