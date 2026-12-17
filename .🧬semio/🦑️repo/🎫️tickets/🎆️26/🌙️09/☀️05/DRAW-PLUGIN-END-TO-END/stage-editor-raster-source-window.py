from pathlib import Path
import difflib,sys
ticket=Path(sys.argv[1])
root=Path("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any")
patch=[]
def stage(p,old,edits):
 new=old
 for before, after in edits:
  assert new.count(before)==1,(str(p),before[:170],new.count(before))
  new=new.replace(before,after,1)
 assert len(str(p).encode("utf-16-le"))//2<256 and new!=old
 patch.extend(difflib.unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile="a/"+str(p),tofile="b/"+str(p)))
editor=root/"✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🦀️.rs"
source=editor.read_text()
a="tool_run_trace: None, lanes: Vec::new()"
assert source.count(a)==1
source=source.replace(a,"tool_run_trace: None, raster_sources_json: None, lanes: Vec::new()")
stage(editor,source,[
 ('point_selection: &[String], locale: semio_plugin::Locale)', "point_selection: &[String], assets: Option<semio_s_artifact_draw_drawing_scene_mounted::LaneView<'_>>, artboard: Option<semio_s_artifact_draw_drawing_scene_mounted::MountedEditorArtboard>, view: &semio_plugin::ViewModel)"),
 ('''fn artboard_scene_records(document: &DrawingSnapshot) -> Vec<DslValue> {
    let artboard = resolve_drawing_artboard(document).unwrap_or(DrawingArtboard { width: 1024.0, height: 1024.0 });''','fn artboard_scene_records(artboard: &DrawingArtboard) -> Vec<DslValue> {'),
 ('''    let artboard_records = artboard_scene_records(document);''','''    let dimensions = artboard.map(|artboard| {
        let [width,height] = artboard.dimensions;
        DrawingArtboard { width, height }
    }).or_else(|| resolve_drawing_artboard(document)).unwrap_or(DrawingArtboard { width: 1024.0, height: 1024.0 });
    let artboard_records = artboard_scene_records(&dimensions);'''),
 ('records.push(semio_s_artifact_draw_drawing_io::image::prepared_scene_node_value(node,document).map_err(|error|semio_plugin::PluginAssemblyError::new("drawing.geometry.image-output",error))?);','records.push(semio_framework_value::ToValue::to_value(node));'),
 ('''    scene_surface(
        DRAWING_PLAY_SURFACE_ID,
        semio_ui_contract::SurfaceKind::Canvas2d,
        &Canvas2dScene { framing: (!config.framed).then(|| semio_plugin::Canvas2dFraming { revision,bounds: semio_s_artifact_draw_drawing_scene::view::bounds(document.artboard.as_ref(),&scene_nodes),padding: 48.0 }), camera_x: config.viewport.x, camera_y: config.viewport.y, zoom: config.viewport.zoom, layers_json: semio_framework_pack_json::to_json_string(&records), snapshot: None, tool_run_trace: None, raster_sources_json: None, lanes: Vec::new() },
        semio_plugin::surface_name(locale, "Drawing canvas", "Zeichenfläche"),
        None,
    )''','''    let layers = semio_framework_pack_json::to_json_string(&records);
    let mut scene = Canvas2dScene::base(config.viewport.x, config.viewport.y, config.viewport.zoom, layers);
    if !config.framed {
        let authored = artboard.map(|artboard| artboard.authored.map(|[width,height]| DrawingArtboard { width, height }))
            .unwrap_or_else(|| document.artboard.clone());
        let bounds = semio_s_artifact_draw_drawing_scene::view::bounds(authored.as_ref(), &scene_nodes);
        scene.framing = Some(semio_plugin::Canvas2dFraming { revision, bounds, padding: 48.0 });
    }
    let name = semio_plugin::surface_name(view.locale, "Drawing canvas", "Zeichenfläche");
    if let Some(assets) = assets {
        let requests = semio_plugin::WindowResourceRequests::scene(view, DRAWING_PLAY_BODY_COMPOSITE)
            .ok_or_else(|| semio_plugin::PluginAssemblyError::new("drawing.editor.page-receiver", "the window has not advertised a scene page receiver"))?;
        return semio_plugin::canvas2d_surface_from_borrowed_pages(DRAWING_PLAY_SURFACE_ID, scene, semio_plugin::Canvas2dSceneLane::RasterSources, assets.lane, assets.digest, assets.segments, name, None, &requests);
    }
    scene_surface(DRAWING_PLAY_SURFACE_ID, semio_ui_contract::SurfaceKind::Canvas2d, &scene, name, None)'''),
])
play=root/"✏️editor/🖥️play-app/🦀️.rs"
source=play.read_text()
stage(play,source,[
 ('|plan,revision,fresh|{let idle=', '|plan,revision,fresh,assets,artboard|{let idle='),
 ('if fresh{point_selection}else{&[]},view_state.locale)}),','if fresh{point_selection}else{&[]},assets,artboard,view_state)}),'),
])
viewer=root/"👁️viewer/🎭️modes/👁️view/🪟️windows/🖼️canvas/🦀️.rs"
source=viewer.read_text()
p=(ticket/"viewer-paged-owned-lane.guarded.patch").read_text().splitlines()
a=[l[1:] for l in p if l.startswith("-pub fn render_mounted_pages")]
b=[l[1:] for l in p if l.startswith("+pub fn render_mounted_pages")]
assert len(a)==len(b)==1 and source.count(a[0])==1
source=source.replace(a[0],b[0],1)
for a in ("tool_run_trace:None,lanes:Vec::new()", "tool_run_trace: None, lanes: Vec::new()"):
 assert source.count(a)==1
 source=source.replace(a,a.replace(",",", raster_sources_json: None,",1),1)
stage(viewer,source,[
 ('semio_plugin::canvas2d_surface_from_borrowed_pages(SURFACE_ID,spine,payload,digest,segments,', 'semio_plugin::canvas2d_surface_from_borrowed_pages(SURFACE_ID,spine,semio_plugin::Canvas2dSceneLane::Layers,payload,digest,segments,'),
])
viewer_app=root/"👁️viewer/🦀️.rs"
source=viewer_app.read_text()
owned=(ticket/"viewer-paged-owned-lane.guarded.patch").read_text().splitlines()
a=[l[1:] for l in owned if l.startswith("-") and "canvas::render_mounted_pages" in l]
b=[l[1:] for l in owned if l.startswith("+") and "canvas::render_mounted_pages" in l]
if a or b:
 assert len(a)==len(b)==1 and source.count(a[0])==1
 source=source.replace(a[0],b[0],1)
stage(viewer_app,source,[
 ('semio_s_artifact_draw_drawing_scene_mounted::with_visual_rasters(operation, |visual| {\n                        visual.lane.zip(visual.bounds).map(|(lane, bounds)| {','semio_s_artifact_draw_drawing_scene_mounted::with_viewer_lane(operation, |lane, bounds| {'),
 ('                        })\n                    }).flatten()','                    })'),
 ('|prepared, revision, _fresh| canvas::render_with_camera','|prepared, revision, _fresh, _, _| canvas::render_with_camera'),
])
(ticket/"editor-raster-source-window.patch").write_text("".join(patch))
print("staged Editor projection and addressed window transport")
