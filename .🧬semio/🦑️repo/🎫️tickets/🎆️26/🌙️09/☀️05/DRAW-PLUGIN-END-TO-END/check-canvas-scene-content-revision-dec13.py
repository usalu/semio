"""🧪 Check the exact staged content revision transition and write-site guards."""
from pathlib import Path
from zipfile import ZipFile
import json,sqlite3,subprocess,sys
ticket=Path(__file__).resolve().parent;out=ticket/'🗑️generated';cases=json.loads((ticket/'canvas-scene-content-revision-cases-dec13.json').read_text())
with sqlite3.connect(':memory:') as db:
    for row in cases:
        changed,next_revision=db.execute('select ? <> ?, ? + (? <> ?)',(row['old'],row['new'],row['revision'],row['old'],row['new'])).fetchone();assert bool(changed)==row['changed'] and next_revision==row['next']
with ZipFile(out/'wgpu-canvas-scene-content-revision-dec13.zip') as z:
    def source(suffix):return z.read(next(n for n in z.namelist() if n.endswith(suffix))).decode()
    node=source('🍃️nodes/🧩️node-model/🦀️.rs');reconcile=source('🔀️reconcile/🌳️ui-tree-reconcile/🦀️.rs');resource=source('🪟️surfaces/🚚️resource/🦀️.rs');sync=source('🔄️interactive-state-sync/🦀️.rs');slot=source('📨️scene_slots/🦀️.rs')
    assert reconcile.index('existing.content_revision == u64::MAX')<reconcile.index('let preserved_scene_identity = presented_scene.or(candidate_scene)')
    assert resource.index('node.content_revision.checked_add(1)')<resource.index('slot.owner.take_original()')<resource.index('node.content_revision = next_revision')
    assert sync.count('node.replace_spec_versioned(WidgetSpec(spec))')==4 and slot.count('content_revision: node.content_revision')==4
    all_sources=[z.read(n).decode() for n in z.namelist() if n.endswith('.rs')]
start=node.index('    pub fn replace_spec_versioned(');end=node.index('\n    }',start)+6;method=node[start:end]
rows=[]
for row in cases:rows.append('('+json.dumps(row['old'])+','+json.dumps(row['new'])+','+str(row['revision'])+','+str(row['changed']).lower()+','+str(row['next'])+')')
rust='''#[derive(PartialEq)] struct WidgetSpec(&'static str);struct Node{spec:WidgetSpec,content_revision:u64} impl Node {\n'''+method+'''\n}
#[test] fn exact_production_method_keeps_stable_revision_and_rejects_overflow(){for (old,new,revision,changed,next) in CASES{let mut n=Node{spec:WidgetSpec(old),content_revision:*revision};assert_eq!(n.replace_spec_versioned(WidgetSpec(new)),Ok(*changed));assert_eq!(n.content_revision,*next);}let mut n=Node{spec:WidgetSpec("a"),content_revision:u64::MAX};assert_eq!(n.replace_spec_versioned(WidgetSpec("b")),Err(()));assert_eq!(n.spec.0,"a");assert_eq!(n.content_revision,u64::MAX);}
const CASES:&[(&str,&str,u64,bool,u64)]=&['''+','.join(rows)+'];'
parsed='\n'.join('mod source_'+str(i)+' {\n'+s+'\n}' for i,s in enumerate(all_sources))
binary=out/('scene-revision.exe' if sys.platform=='win32' else 'scene-revision')
try:
    subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','-Zparse-crate-root-only','-'],input=parsed,text=True,check=True)
    subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','--test','-','-o',str(binary)],input=rust,text=True,check=True);subprocess.run([str(binary.resolve()),'--nocapture'],check=True)
finally:binary.unlink(missing_ok=True)
print('SQLite',sqlite3.sqlite_version,'matched revision fixture; exact staged Rust parsed')
