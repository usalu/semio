"""🧷 Type-check the exact app render callback inside the coherent staged Tool crate."""
from pathlib import Path
import hashlib,os,subprocess,zipfile
p=Path(__file__).parent.resolve();g=p/'🗑️generated';ea=g/'ea';out=ea/'cb';out.mkdir(exist_ok=True)
def sha(b):return hashlib.sha256(b).hexdigest()
for q,h in [(g/'draw-editor-paired-gesture-frame-dec13.zip','e119bed8d040ef7c0a55e0e783a857c6cd1b682b5cda93c588721a0361a3a182'),(ea/'canvas.rsp','aac8a66f9e498b9c24b30d771b60f7f9ca0c457046f34ba88dc567b23722e775'),(ea/'tool/s000.rs','0b620daff6240aadf64ac0fd7d3fd3c111404cd7cbeacd080c07f981c94a3bdf')]:assert sha(q.read_bytes())==h,q
with zipfile.ZipFile(g/'draw-editor-paired-gesture-frame-dec13.zip') as z:
 n=next(n for n in z.namelist() if '/✏️editor/' in n and n.endswith('/🖥️play-app/🦀️.rs'));app=z.read(n).decode();assert sha(app.encode())=='a659cfcc6c8e60a15bf5c97333d797e13df3165bf23b2f278d0333b6c2a102b4'
 start=app.index('DRAWING_PLAY_BODY_COMPOSITE => ')+len('DRAWING_PLAY_BODY_COMPOSITE => ');end=app.index(',\n        DRAWING_PLAY_BODY_LAYERS',start);expr=app[start:end];assert expr.count('doc.render_operation()')==1;expr=expr.replace('doc.render_operation()','render')
header="""
#[allow(dead_code)]
fn staged_editor_callback_witness(render:Option<semio_plugin::AppRenderOperationContext>,document:&semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot,config:&crate::modes::edit::windows::canvas::config::DrawingCanvasWindowConfig,preview:&DrawingGesturePreview,active_utility:&str,selection:&[String],point_selection:&[String],view_state:&semio_plugin::ViewModel)->semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode>{
 use crate::modes::edit::windows::canvas as canvas_window;
"""
source=(ea/'tool/s000.rs').read_text()+'\n'+header+expr+'\n}\n';(out/'root.rs').write_text(source)
response=(ea/'canvas.rsp').read_text();old=str(ea/'tool/s000.rs');assert response.count(old)==1;response=response.replace(old,str(out/'root.rs'));old=str(ea/'tool/libsemio_s_artifact_draw_drawing_editor_tool.rmeta');assert response.count(old)==1;response=response.replace(old,str(out/'callback.rmeta'));(out/'compile.rsp').write_text(response)
manifest=Path.cwd()/'✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/✏️editor/🪆️1-any/🎮️commands/🖱️canvas-pointer-down/📦️packages/🦀️rust';subprocess.run(['repo','tools','exec','--light','rustc','--','@'+str(out/'compile.rsp')],check=True,timeout=180,env={**os.environ,'TMPDIR':str(out),'CARGO_MANIFEST_DIR':str(manifest)})
print('exact callback',sha(expr.encode()),'metadata',sha((out/'callback.rmeta').read_bytes()),flush=True)
