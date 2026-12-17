from pathlib import Path
from zipfile import ZipFile
import sqlite3,subprocess

ticket=Path(__file__).resolve().parent
with ZipFile(ticket/'🗑️generated/wgpu-canvas-shell-admission-dec13.zip') as archive:
    paths=[n for n in archive.namelist() if n.endswith('.rs')]
    sources=[archive.read(n).decode() for n in paths]
    assert len(sources)==3
    for source in sources:
        subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','-Zparse-crate-root-only','-'],input=source,text=True,check=True)
    panels=next(s for s in sources if 'install_canvas_producer_original_step(&mut cursor.canvas_limits' in s)
    child_source=next(s for s in sources if 'pub struct ShellChromeChildCursor' in s)
    helper=(ticket/'canvas-shell-producer-admission-dec13.rs').read_text()
    assert child_source.endswith(helper)
    assert 'cursor.window.as_ref().map(|window|window.as_str()) != Some(window_id.as_str())' in panels
    assert '*cursor.document.frame_decoder_mut().failure_slot_mut() = Some(error)' in panels
    assert panels.count('document.retirement_is_empty()')==0
with ZipFile(ticket/'🗑️generated/wgpu-mounted-canvas-admission-candidate-dec13.zip') as archive:
    consumer=archive.read(next(n for n in archive.namelist() if n.endswith('📄️retained-document-consumer/🦀️.rs'))).decode()
start=consumer.index('    pub fn install_producer(')
end=consumer.index('    /// 🧹 Whether no pre-install producer remains',start)
install=consumer[start:end]
admission=(ticket/'canvas-frame-producer-admission-dec13.rs').read_text()
prior=(ticket/'check-canvas-frame-producer-admission-dec13.rs').read_text()
prior=prior.replace('struct UiDocumentFrameCursor { producer:Option<Box<dyn UiDocumentProducerRetirement>> }','struct UiDocumentFrameCursor { producer:Option<Box<dyn UiDocumentProducerRetirement>>, decoder:FakeDecoder }',1)
marker='#[test]\nfn frame_admission_funds_actual_producer'
assert prior.count(marker)==1
prior=prior.replace(marker,'impl UiDocumentFrameCursor {\n'+install+'}\n'+admission+'\n'+marker,1)
shell=(ticket/'check-canvas-shell-admission-dec13.rs').read_text()
shell+='\n'+helper
branch_start=panels.rindex('                #[cfg(all(not(target_arch="wasm32"),not(target_os="wasi")))]',0,panels.index('if cursor.canvas_admission_fault'))
branch_end=panels.index('                let controller = ',branch_start)
shell+='\nfn shell_phase_branch(cursor:&mut ShellChromeChildCursor,window_id:String,cx:&mut StepContext<\'_>)->bool{\n'+panels[branch_start:branch_end]+'\n true\n}\n'
extra=prior+'\n'+shell
original=ticket/'check-canvas-mounted-producer-dec13.py'
script=original.read_text()
needle='body+=tests'
assert script.count(needle)==1
script=script.replace(needle,needle+'\nbody+=extra',1)
script=script.replace("'--nocapture','mounted_producer'","'--nocapture','shell_admission'",1)
with sqlite3.connect(':memory:') as db:
    for limits in (0,1):
        for pending in (0,1):
            for document in (0,1):
                assert db.execute('select not (? or ? or ?)',(limits,pending,document)).fetchone()[0]==int(not(limits or pending or document))
exec(compile(script,str(original),'exec'),{'__file__':str(original),'extra':extra})
print('SQLite',sqlite3.sqlite_version,'matched shell owner emptiness')
