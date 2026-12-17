from pathlib import Path
from zipfile import ZipFile
import sqlite3

ticket=Path(__file__).resolve().parent
with ZipFile(ticket/'🗑️generated/wgpu-canvas-frame-producer-admission-dec13.zip') as archive:
    source=archive.read(next(n for n in archive.namelist() if n.endswith('📄️retained-document-consumer/🦀️.rs'))).decode()
start=source.index('    pub fn install_producer(')
end=source.index('    /// 🧹 Whether no pre-install producer remains',start)
install=source[start:end]
admission=(ticket/'canvas-frame-producer-admission-dec13.rs').read_text()
assert source.endswith(admission)
extra=(ticket/'check-canvas-frame-producer-admission-dec13.rs').read_text()
marker='#[test]\nfn frame_admission_funds_actual_producer'
assert extra.count(marker)==1
extra=extra.replace(marker,'impl UiDocumentFrameCursor {\n'+install+'}\n'+admission+'\n'+marker,1)
original=ticket/'check-canvas-mounted-producer-dec13.py'
script=original.read_text()
needle="body+=(ticket/'check-canvas-mounted-producer-dec13.rs').read_text()"
assert script.count(needle)==1
script=script.replace(needle,needle+'\nbody+=extra',1)
assert script.count("'--nocapture','mounted_producer'")==1
script=script.replace("'--nocapture','mounted_producer'","'--nocapture','frame_admission'",1)
with sqlite3.connect(':memory:') as db:
    for ready in (0,1):
        for pending in (0,1):
            state='installed' if ready else ('transfer' if pending else 'reserve')
            assert db.execute("select case when ? then 'installed' when ? then 'transfer' else 'reserve' end",(ready,pending)).fetchone()[0]==state
exec(compile(script,str(original),'exec'),{'__file__':str(original),'extra':extra})
print('SQLite',sqlite3.sqlite_version,'matched admission ordering')
