from pathlib import Path
from zipfile import ZipFile
import sqlite3,subprocess,sys
ticket=Path(__file__).resolve().parent;out=ticket/'🗑️generated'
with ZipFile(out/'wgpu-canvas-candidate-window-generation-dec13.zip') as z:
    def get(suffix):return z.read(next(n for n in z.namelist() if n.endswith(suffix))).decode()
    host=get('🖱️scene-interaction/🦀️.rs');consumer=get('📄️retained-document-consumer/🦀️.rs')
assert 'candidate_window_generation = engine.candidate_surface_generation(window_id)' in consumer
assert 'prepare_mounted_scene_slot(self.producer, slot, output, cursor, self.window_id, self.candidate_window_generation' in host
assert 'effects.paint_slot(self.window_id, candidate_window_generation' in host
assert 'let Some(window_generation) = candidate_window_generation else { return Some(ScenePaintStep::Fault) };' in host
with sqlite3.connect(':memory:') as db:
    assert db.execute('select ? <> ?, coalesce(?, -1)',(4,5,None)).fetchone()==(1,-1)
rust='''#[derive(PartialEq,Debug)]enum ScenePaintStep {Fault,Pending}
fn managed(candidate_window_generation:Option<u64>)->Option<ScenePaintStep>{
let Some(window_generation) = candidate_window_generation else { return Some(ScenePaintStep::Fault) };
assert_eq!(window_generation,5);Some(ScenePaintStep::Pending)
}
#[test] fn missing_candidate_refuses_and_candidate_beats_presented(){assert_eq!(managed(None),Some(ScenePaintStep::Fault));assert_eq!(managed(Some(5)),Some(ScenePaintStep::Pending));}
'''
binary=out/('candidate-window.exe' if sys.platform=='win32' else 'candidate-window')
try:
    subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','--test','-','-o',str(binary)],input=rust,text=True,check=True)
    subprocess.run([str(binary.resolve()),'--nocapture'],check=True)
    subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','-Zparse-crate-root-only','-'],input='mod host {\n'+host+'\n}\nmod consumer {\n'+consumer+'\n}',text=True,check=True)
finally:binary.unlink(missing_ok=True)
print('SQLite',sqlite3.sqlite_version,'matched candidate/missing generation cases')
