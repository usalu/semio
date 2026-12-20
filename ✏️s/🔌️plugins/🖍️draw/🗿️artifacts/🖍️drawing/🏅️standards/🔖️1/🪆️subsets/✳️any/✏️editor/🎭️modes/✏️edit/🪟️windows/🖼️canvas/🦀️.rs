//! 🖼️ Drawing play app — the canvas window's render() (constitutional: was `ui`'s `Render` region).

use crate::{draft_preview_segments, shape_preview_segments, DrawingGesturePreview, DrawingGesturePreviewPhase};
use semio_s_artifact_draw_drawing_geometry::resolve_drawing_artboard;
use semio_s_artifact_draw_drawing_model::{DrawingArtboard, PathSegment};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_framework_value::DslValue;
use semio_plugin::{scene_surface, BuiltNode, Canvas2dScene, UiAssemblyResult};

pub const DRAWING_PLAY_WINDOW_CANVAS: &str = "drawing-composite";
pub const DRAWING_PLAY_SURFACE_ID: &str = "drawing.play.composite";
pub const DRAWING_PLAY_BODY_COMPOSITE: &str = "drawing.play.composite";

#[path = "🎚️config/🦀️.rs"]
pub mod config;
#[path = "🫧️transient/🦀️.rs"]
pub mod transient;

const DRAWING_OVERLAY_SELECTION_STROKE: [f64; 4] = [0.98, 0.75, 0.14, 0.95];
const DRAWING_OVERLAY_SELECTION_FILL: [f64; 4] = [0.98, 0.75, 0.14, 0.16];
const DRAWING_OVERLAY_MARQUEE_STROKE: [f64; 4] = [0.36, 0.65, 0.98, 0.9];
const DRAWING_OVERLAY_MARQUEE_FILL: [f64; 4] = [0.36, 0.65, 0.98, 0.12];
const DRAWING_ARTBOARD_FILL: [f64; 4] = [0.969, 0.953, 0.890, 1.0];
const DRAWING_ARTBOARD_STROKE: [f64; 4] = [0.198, 0.223, 0.205, 0.55];
const DRAWING_ARTBOARD_LABEL: [f64; 4] = [0.198, 0.223, 0.205, 0.92];

fn overlay_record<T: semio_framework_value::ToValue + ?Sized>(id: &str, transform: [f64; 6], segments: &T, fill: Option<[f64; 4]>, stroke_color: [f64; 4], stroke_width: f64) -> DslValue {
    DslValue::object([
        ("id".to_string(), DslValue::String(id.to_string())),
        ("role".to_string(), DslValue::String("overlay".to_string())),
        ("transform".to_string(), semio_framework_value::ToValue::to_value(&transform.to_vec())),
        ("segments".to_string(), semio_framework_value::ToValue::to_value(segments)),
        ("fill".to_string(), fill.map_or(DslValue::Null, |color| DslValue::object([("kind".to_string(), DslValue::String("solid".to_string())), ("color".to_string(), semio_framework_value::ToValue::to_value(&color.to_vec()))]))),
        (
            "stroke".to_string(),
            DslValue::object([
                ("color".to_string(), semio_framework_value::ToValue::to_value(&stroke_color.to_vec())),
                ("width".to_string(), DslValue::float(stroke_width)),
                ("cap".to_string(), DslValue::String("round".to_string())),
                ("join".to_string(), DslValue::String("round".to_string())),
            ]),
        ),
        ("opacity".to_string(), DslValue::float(1.0)),
        ("blendMode".to_string(), DslValue::String("normal".to_string())),
        ("visible".to_string(), DslValue::Bool(true)),
        ("fillRule".to_string(), DslValue::String("evenodd".to_string())),
    ])
}

/// 📐️ Formats one artboard edge length for the dimension label (integers stay bare).
fn format_artboard_dimension(value: f64) -> String {
    if (value - value.round()).abs() < 1e-6 {
        format!("{}", value.round() as i64)
    } else {
        format!("{value:.2}")
    }
}

/// 🖼️ Artboard paper + `W × H` dimension label — drawn under document content.
fn artboard_scene_records(artboard: &DrawingArtboard) -> Vec<DslValue> {
    let width = artboard.width.max(1.0);
    let height = artboard.height.max(1.0);
    let segments = vec![PathSegment::Move { to: [0.0, 0.0] }, PathSegment::Line { to: [width, 0.0] }, PathSegment::Line { to: [width, height] }, PathSegment::Line { to: [0.0, height] }, PathSegment::Close];
    let label = format!("{} × {}", format_artboard_dimension(width), format_artboard_dimension(height));
    let label_size = 12.0_f64;
    let label_x = (width * 0.5) - (label.len() as f64 * label_size * 0.28);
    vec![
        overlay_record("artboard:frame", [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], &segments, Some(DRAWING_ARTBOARD_FILL), DRAWING_ARTBOARD_STROKE, 1.0),
        DslValue::object([
            ("id".to_string(), DslValue::String("artboard:dimensions".to_string())),
            ("role".to_string(), DslValue::String("overlay".to_string())),
            ("transform".to_string(), semio_framework_value::ToValue::to_value(&vec![1.0_f64, 0.0, 0.0, 1.0, label_x, height + label_size * 0.35])),
            ("segments".to_string(), DslValue::Array(Vec::new())),
            ("fill".to_string(), DslValue::object([("kind".to_string(), DslValue::String("solid".to_string())), ("color".to_string(), semio_framework_value::ToValue::to_value(&DRAWING_ARTBOARD_LABEL.to_vec()))])),
            ("opacity".to_string(), DslValue::float(1.0)),
            ("blendMode".to_string(), DslValue::String("normal".to_string())),
            ("visible".to_string(), DslValue::Bool(true)),
            ("text".to_string(), DslValue::object([("content".to_string(), DslValue::String(label)), ("size".to_string(), DslValue::float(label_size)), ("fontFamily".to_string(), DslValue::String(semio_s_artifact_draw_drawing_model::font_family::DrawingFontFamily::Anta.catalog_family().to_string()))])),
        ]),
    ]
}

/// 🎯️ Projects the request-owned selection and the retained gesture preview into shared canvas paths.
pub fn project_scene(prepared: Option<&semio_s_artifact_draw_drawing_scene_paint::scene::PreparedScene>, revision: u32, document: &DrawingSnapshot, config: &config::DrawingCanvasWindowConfig, preview: &DrawingGesturePreview, active_utility: &str, selection: &[String], point_selection: &[String], frame: Option<semio_s_artifact_draw_drawing_scene_mounted::MountedFrame>) -> UiAssemblyResult<Canvas2dScene> {
    let plan=prepared.map(|scene|&scene.plan);
    let mut scene_nodes=match plan{Some(plan)=>semio_s_artifact_draw_drawing_scene::view::nodes(plan,preview.transformation.as_ref()).map_err(|error|semio_plugin::PluginAssemblyError::new("drawing.geometry.canvas",error.to_string()))?,None=>Vec::new()};
    let selected_bounds=if let Some(scene)=prepared{semio_s_artifact_draw_drawing_scene_paint::scene::query::prepared_selection_bounds(scene,selection).map_err(|error|semio_plugin::PluginAssemblyError::new("drawing.geometry.selection",error.to_string()))?.map(|[x,y,r,b]|[x,y,r-x,b-y])}else{None};
    if let Some(movement)=&preview.node_translation {
        for node in &mut scene_nodes {
            let points=movement.targets.iter().filter(|target|target.layer_id==node.id).map(|target|semio_s_artifact_draw_drawing_geometry::editing::PathPointRef {index:target.index,point:target.point}).collect::<Vec<_>>();
            if points.is_empty() {continue;}
            if let Ok(segments)=semio_s_artifact_draw_drawing_geometry::editing::translate_world_path_points(node.segments.iter(),&points,node.transform,movement.delta) {node.segments=std::borrow::Cow::Owned(segments);}
        }
    }
    let artboard = frame.map(|frame|DrawingArtboard{width:frame.dimensions[0],height:frame.dimensions[1]}).unwrap_or_else(||resolve_drawing_artboard(document).unwrap_or(DrawingArtboard { width: 1024.0, height: 1024.0 }));
    let artboard_records = artboard_scene_records(&artboard);
    let mut records: Vec<DslValue> = Vec::with_capacity(scene_nodes.len() + artboard_records.len() + 4);
    records.push(DslValue::object([("id".to_string(), DslValue::String("meta:utility".to_string())), ("role".to_string(), DslValue::String("meta".to_string())), ("utility".to_string(), DslValue::String(active_utility.to_string()))]));
    records.extend(artboard_records);
    for node in &scene_nodes {
        records.push(semio_framework_value::ToValue::to_value(node));
    }
    if active_utility=="editNodes" {
        let zoom=config.viewport.zoom.max(1e-6);
        for node in scene_nodes.iter().filter(|node|selection.iter().any(|id|id==node.id)) {
            if !matches!(semio_s_artifact_draw_drawing_model::find_drawing_layer(document,&node.id),Some(semio_s_artifact_draw_drawing_model::DrawingLayerNode::Path(_))) || semio_s_artifact_draw_drawing_model::drawing_layer_is_locked(document,&node.id) {continue;}
            let [a,b,c,d,e,f]=node.transform;
            let world=|point:[f64;2]|[a*point[0]+c*point[1]+e,b*point[0]+d*point[1]+f];
            let selected=point_selection.iter().filter_map(|id|semio_s_artifact_draw_drawing_editor_interaction::points::parse_point_id(id)).filter(|point|point.layer_id==node.id).collect::<Vec<_>>();
            let geometry=if selected.is_empty() {None} else {match semio_s_artifact_draw_drawing_model::find_drawing_layer(document,&node.id) {Some(semio_s_artifact_draw_drawing_model::DrawingLayerNode::Path(path))=>semio_s_artifact_draw_drawing_editor_interaction::points::geometry_id(&path.segments),_=>None}};
            let selected_point=|index,point|selected.iter().any(|reference|reference.index==index && reference.point==point && Some(reference.geometry)==geometry.as_deref());
            let mut anchors=Vec::new();let mut controls=Vec::new();let mut stems=Vec::new();
            let mut selected_anchors=Vec::new();let mut selected_controls=Vec::new();
            let mut previous=[0.0,0.0];let mut start=previous;
            for (index,segment) in node.segments.iter().enumerate() {
                let to=match segment {PathSegment::Move {to}|PathSegment::Line {to}|PathSegment::Quad {to,..}|PathSegment::Cubic {to,..}|PathSegment::Arc {to,..}=>*to,PathSegment::Close=>{previous=start;continue;}};
                let mut control=|point:[f64;2],anchor:[f64;2],kind| {
                    let [x,y]=world(point);let radius=4.0/zoom;
                    let target=if selected_point(index,kind) {&mut selected_controls} else {&mut controls};
                    target.extend([PathSegment::Move {to:[x,y-radius]},PathSegment::Line {to:[x+radius,y]},PathSegment::Line {to:[x,y+radius]},PathSegment::Line {to:[x-radius,y]},PathSegment::Close]);
                    stems.extend([PathSegment::Move {to:world(anchor)},PathSegment::Line {to:[x,y]}]);
                };
                match segment {
                    PathSegment::Move {..}=>start=to,
                    PathSegment::Quad {ctrl,..}=>{control(*ctrl,previous,semio_s_artifact_draw_drawing_geometry::editing::PathPoint::Control1);stems.extend([PathSegment::Move {to:world(*ctrl)},PathSegment::Line {to:world(to)}]);},
                    PathSegment::Cubic {ctrl1,ctrl2,..}=>{control(*ctrl1,previous,semio_s_artifact_draw_drawing_geometry::editing::PathPoint::Control1);control(*ctrl2,to,semio_s_artifact_draw_drawing_geometry::editing::PathPoint::Control2);},
                    _=>{},
                }
                let [x,y]=world(to);let radius=4.0/zoom;
                let target=if selected_point(index,semio_s_artifact_draw_drawing_geometry::editing::PathPoint::Anchor) {&mut selected_anchors} else {&mut anchors};
                target.extend([PathSegment::Move {to:[x-radius,y-radius]},PathSegment::Line {to:[x+radius,y-radius]},PathSegment::Line {to:[x+radius,y+radius]},PathSegment::Line {to:[x-radius,y+radius]},PathSegment::Close]);
                previous=to;
            }
            let identity=[1.0,0.0,0.0,1.0,0.0,0.0];
            records.push(overlay_record(&format!("overlay:node:{}:stems",node.id),identity,&stems,None,DRAWING_OVERLAY_MARQUEE_STROKE,1.0/zoom));
            records.push(overlay_record(&format!("overlay:node:{}:controls",node.id),identity,&controls,Some([1.0;4]),DRAWING_OVERLAY_MARQUEE_STROKE,1.0/zoom));
            records.push(overlay_record(&format!("overlay:node:{}:anchors",node.id),identity,&anchors,Some([1.0;4]),DRAWING_OVERLAY_SELECTION_STROKE,1.0/zoom));
            records.push(overlay_record(&format!("overlay:node:{}:selected-controls",node.id),identity,&selected_controls,Some(DRAWING_OVERLAY_MARQUEE_STROKE),DRAWING_OVERLAY_MARQUEE_STROKE,1.0/zoom));
            records.push(overlay_record(&format!("overlay:node:{}:selected-anchors",node.id),identity,&selected_anchors,Some(DRAWING_OVERLAY_SELECTION_STROKE),DRAWING_OVERLAY_SELECTION_STROKE,1.0/zoom));
        }
    }
    if active_utility=="selectDirect" {
        if let Some(bounds)=selected_bounds {
            let [x,y,w,h]=bounds;
            let transform=preview.transformation.as_ref().map_or([1.0,0.0,0.0,1.0,0.0,0.0],|(_,matrix)|*matrix);
            let zoom=config.viewport.zoom.max(1e-6);
            let outline=vec![PathSegment::Move {to:[x,y]},PathSegment::Line {to:[x+w,y]},PathSegment::Line {to:[x+w,y+h]},PathSegment::Line {to:[x,y+h]},PathSegment::Close];
            records.push(overlay_record("overlay:selection-bounds",transform,&outline,None,DRAWING_OVERLAY_SELECTION_STROKE,1.0/zoom));
            let points=semio_s_artifact_draw_drawing_geometry::handles::handle_points(bounds,zoom);
            let connector=vec![PathSegment::Move {to:points[1]},PathSegment::Line {to:points[8]}];
            records.push(overlay_record("overlay:rotation-stem",transform,&connector,None,DRAWING_OVERLAY_SELECTION_STROKE,1.0/zoom));
            for (index,point) in points.into_iter().enumerate() {
                let [a,b,c,d,e,f]=transform;
                let [cx,cy]=[a*point[0]+c*point[1]+e,b*point[0]+d*point[1]+f];
                let radius=4.0/zoom;
                let square=vec![PathSegment::Move {to:[cx-radius,cy-radius]},PathSegment::Line {to:[cx+radius,cy-radius]},PathSegment::Line {to:[cx+radius,cy+radius]},PathSegment::Line {to:[cx-radius,cy+radius]},PathSegment::Close];
                records.push(overlay_record(&format!("overlay:transform-handle:{index}"),[1.0,0.0,0.0,1.0,0.0,0.0],&square,Some([1.0,1.0,1.0,1.0]),DRAWING_OVERLAY_SELECTION_STROKE,1.0/zoom));
            }
        }
    }
    if preview.phase == DrawingGesturePreviewPhase::Marquee {
        let ctx = &preview.context;
        let x = ctx.start[0].min(ctx.cursor[0]);
        let y = ctx.start[1].min(ctx.cursor[1]);
        let width = (ctx.cursor[0] - ctx.start[0]).abs();
        let height = (ctx.cursor[1] - ctx.start[1]).abs();
        let segments = if ctx.method == "lasso" {
            let mut segments=ctx.points.iter().enumerate().map(|(index,point)| if index==0 { PathSegment::Move { to: *point } } else { PathSegment::Line { to: *point } }).collect::<Vec<_>>();
            segments.push(PathSegment::Line { to: ctx.cursor });
            segments.push(PathSegment::Close);
            segments
        } else { vec![PathSegment::Move { to: [x, y] }, PathSegment::Line { to: [x + width, y] }, PathSegment::Line { to: [x + width, y + height] }, PathSegment::Line { to: [x, y + height] }, PathSegment::Close] };
        records.push(overlay_record("overlay:marquee", [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], &segments, Some(DRAWING_OVERLAY_MARQUEE_FILL), DRAWING_OVERLAY_MARQUEE_STROKE, 1.0));
    } else if preview.phase == DrawingGesturePreviewPhase::Shape {
        let ctx = &preview.context;
        let segments = shape_preview_segments(&ctx.utility, ctx.start, ctx.cursor).iter().cloned().collect::<Vec<_>>();
        records.push(overlay_record("overlay:preview", [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], &segments, Some(DRAWING_OVERLAY_SELECTION_FILL), DRAWING_OVERLAY_SELECTION_STROKE, 1.5));
    } else if preview.phase == DrawingGesturePreviewPhase::Draft {
        let ctx = &preview.context;
        let segments = draft_preview_segments(&ctx.utility, &ctx.points, ctx.cursor).iter().cloned().collect::<Vec<_>>();
        records.push(overlay_record("overlay:preview", [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], &segments, Some(DRAWING_OVERLAY_SELECTION_FILL), DRAWING_OVERLAY_SELECTION_STROKE, 1.5));
    }
    let mut scene=Canvas2dScene::base(config.viewport.x,config.viewport.y,config.viewport.zoom,semio_framework_pack_json::to_json_string(&records));
    if !config.framed{scene.framing=Some(semio_plugin::Canvas2dFraming{revision,bounds:frame.map_or_else(||semio_s_artifact_draw_drawing_scene::view::bounds(document.artboard.as_ref(),&scene_nodes),|frame|frame.bounds),padding:48.0});}
    Ok(scene)
}

/// 🖼️ Publishes the exact mounted raster lane with the editor's interactive scene.
pub fn render<S:semio_plugin::ScenePageSegment>(prepared:Option<&semio_s_artifact_draw_drawing_scene_paint::scene::PreparedScene>,revision:u32,document:&DrawingSnapshot,config:&config::DrawingCanvasWindowConfig,preview:&DrawingGesturePreview,active_utility:&str,selection:&[String],point_selection:&[String],raster:Option<(&semio_framework_value::paged::PagedBytes<{usize::MAX}>,u64,&[S])>,frame:Option<([f64;2],[f64;4])>,view:&semio_plugin::ViewModel)->UiAssemblyResult<BuiltNode>{
    if raster.is_some()!=frame.is_some()||raster.is_some()&&prepared.is_none()||raster.is_none()&&prepared.is_some_and(|scene|scene.plan.nodes.iter().any(|node|matches!(&node.content,semio_s_artifact_draw_drawing_scene::preparation::DocumentSceneContent::Image{..}))){return Err(semio_plugin::PluginAssemblyError::new("drawing.geometry.canvas","Raster scene publication required"))}
    let scene=project_scene(prepared,revision,document,config,preview,active_utility,selection,point_selection,frame.map(|(dimensions,bounds)|semio_s_artifact_draw_drawing_scene_mounted::MountedFrame{dimensions,bounds}))?;
    let name=semio_plugin::surface_name(view.locale,"Drawing canvas","Zeichenfläche");
    if let Some((lane,digest,segments))=raster{
        let requests=semio_plugin::WindowResourceRequests::scene(view,DRAWING_PLAY_BODY_COMPOSITE).ok_or_else(||semio_plugin::PluginAssemblyError::new("drawing.geometry.canvas","Raster scene page receiver required"))?;
        return semio_plugin::canvas2d_surface_from_borrowed_pages(DRAWING_PLAY_SURFACE_ID,scene,semio_plugin::Canvas2dSceneLane::RasterSources,lane,digest,segments,name,None,&requests)
    }
    scene_surface(DRAWING_PLAY_SURFACE_ID,semio_ui_contract::SurfaceKind::Canvas2d,&scene,name,None)
}

#[cfg(test)]
mod tests{
 use super::*;
 use semio_s_artifact_draw_drawing_scene_mounted::{LaneSegment,MountedFrame};
 #[test]
 fn editor_projects_the_captured_frame_for_a_newer_snapshot(){let document=DrawingSnapshot{artboard:Some(DrawingArtboard{width:800.0,height:900.0}),..Default::default()};let frame=MountedFrame{dimensions:[100.0,120.0],bounds:[-2.0,-3.0,110.0,130.0]};let scene=project_scene(None,7,&document,&config::DrawingCanvasWindowConfig::default(),&DrawingGesturePreview::default(),"selectDirect",&[],&[],Some(frame)).unwrap();let records:Vec<serde_json::Value>=serde_json::from_str(&scene.layers_json).unwrap();assert_eq!(records.iter().find(|row|row["id"]=="artboard:dimensions").unwrap()["text"]["content"],"100 × 120");assert_eq!(scene.framing.unwrap().bounds,frame.bounds);}
 #[test]
 fn editor_rejects_unpaired_raster_publication(){let document=DrawingSnapshot::default();let config=config::DrawingCanvasWindowConfig::default();let preview=DrawingGesturePreview::default();let view=semio_plugin::ViewModel::new(semio_plugin::Locale::En,semio_plugin::Terminology::Native);let empty=semio_framework_value::paged::PagedBytes::<{usize::MAX}>::default();let frame=MountedFrame{dimensions:[1.0,1.0],bounds:[0.0,0.0,1.0,1.0]};let lane=||(&empty,0,&[] as &[LaneSegment]);let node=render::<LaneSegment>(None,0,&document,&config,&preview,"selectDirect",&[],&[],None,None,&view).unwrap();semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).unwrap();assert!(render(None,0,&document,&config,&preview,"selectDirect",&[],&[],Some(lane()),Some((frame.dimensions,frame.bounds)),&view).is_err());assert!(render::<LaneSegment>(None,0,&document,&config,&preview,"selectDirect",&[],&[],None,Some((frame.dimensions,frame.bounds)),&view).is_err());}
}
