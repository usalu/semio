from pathlib import Path
from zipfile import ZipFile
import sqlite3,subprocess,sys

ticket=Path(__file__).resolve().parent
with ZipFile(ticket/'🗑️generated/wgpu-canvas-managed-frame-loan-dec13.zip') as archive:
    source=archive.read(next(n for n in archive.namelist() if n.endswith('📄️retained-document-consumer/🦀️.rs'))).decode()
assert 'fn managed_canvas_paint_loan_enabled()->bool{false}' in source
assert source.index('*frame_receipt=Some(receipt)')<source.index('let Some(receipt)=cursor.native_frame_receipt else')
assert 'if self.native_frame_receipt.is_some() || self.native_frame_receipt_attempted { return Ok(InteractiveJobCloseStep::Blocked); }' in source
subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','-Zparse-crate-root-only','-'],input=source,text=True,check=True)
start=source.index('/// 🧮 Divides one turn between the retained frame and its original producer.')
end=source.index('/// 🧺 Keeps one document',start)
helpers=source[start:end]
template=(ticket/'canvas-managed-frame-loan-dec13.rs').read_text()
head=template[:template.index('                } else {\nLEGACY_PAINT')]
host_start=source.index('                let mut scene_host = FrameworkSceneHost {',source.index('let paint = if metered_frame && managed_canvas_paint_loan_enabled()'))
host_end=source.index('                            let (paint,receipt)=engine.frame_into_step',host_start)
host=source[host_start:host_end]
assert 'managed_enabled: true' in host and 'producer_failure: Some(producer_failure)' in host
head=head.replace('HOST_CONSTRUCTION',host)
branch='fn run(cursor:&mut Cursor,step:&mut StepContext<\'_>,engine:&mut Engine,ctx:&mut Ctx<\'_>)->bool{\nlet metered_frame=true;let demand=RetainedCloneGrant::default();let window_id="w";let viewport=();let owner=();let candidate_document_generation=Some(1);let candidate_window_generation=Some(1);let generation=1;let document_generation=1;let driver_drag=();let frame_effects=None;let mut world=();let mut resources=();let mut hosts=Hosts{chrome_labels:(),world3d_states:&mut world,world_resources:&mut resources};\n'+head+'\n} else { return false }; let _=paint;true\n}\n'
rust=(ticket/'check-canvas-managed-frame-loan-dec13.rs').read_text().replace('// EXACT_HELPERS',helpers).replace('// EXACT_BRANCH',branch)
binary=ticket/'🗑️generated'/('managed-frame-loan.exe' if sys.platform=='win32' else 'managed-frame-loan')
try:
    subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','--test','-','-o',str(binary)],input=rust,text=True,check=True)
    subprocess.run([str(binary.resolve())],check=True)
finally:binary.unlink(missing_ok=True)
with sqlite3.connect(':memory:') as db:
    for total in range(2,20):
        for required in range(total+1):
            for favor in (0,1):
                frame=max(required,total//2+favor*(total%2))
                assert db.execute('select max(?,(?/2)+(?*(?%2)))',(required,total,favor,total)).fetchone()[0]==frame
print('SQLite',sqlite3.sqlite_version,'matched disjoint split')
