"""🩹 Compare actual Part 29 correction registry and date gate with SQLite."""
import csv, sqlite3, subprocess, tempfile
from pathlib import Path
root=Path.cwd(); ticket=Path(__file__).parent
artifact=root/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805'
source=(artifact/'🦀️.rs').read_text()
entries=source.split('pub const CORRECTION_OVERLAYS: &[CorrectionOverlay] = &[',1)[1].split('\n];',1)[0]
method=source.split('impl CorrectionOverlay {',1)[1].split('\n}',1)[0]
fixture=artifact/'🧪️tests/🔬️unit/🧫️fixtures/part29-registry.tsv'
rows=list(csv.DictReader(fixture.open(),delimiter='\t'))
rust='''#![allow(dead_code)]
#[derive(Clone,Copy)] struct SheetId(u16);
#[derive(Clone,Copy)] struct EditionId(u16,u8);
impl EditionId { const fn new(y:u16,m:u8)->Self { Self(y,m) } fn key(self)->u32 { self.0 as u32*100+self.1 as u32 } }
struct CorrectionOverlay { id:&'static str, sheet:SheetId, base_edition:EditionId, effective:EditionId, summary_de:&'static str, summary_en:&'static str }
impl CorrectionOverlay {'''+method+'''
}
const OVERLAYS:&[CorrectionOverlay]=&['''+entries+'''
];
fn main(){ for row in OVERLAYS.iter().filter(|r|r.sheet.0==29) { for date in [202603u32,202604u32] { let d=EditionId::new((date/100) as u16,(date%100) as u8); println!("{}\\t{}\\t{}\\t{}\\t{}",row.id,row.base_edition.key(),row.effective.key(),date,row.applies_as_of(d) as u8); } } }
'''
generated=ticket/'🗑️generated';generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix='vdi29-registry-check-',dir=generated) as work:
    p=Path(work); (p/'main.rs').write_text(rust); subprocess.run(['rustc','--edition=2021',str(p/'main.rs'),'-o',str(p/'check')],check=True)
    observed=[line.split('\t') for line in subprocess.check_output([str(p/'check')],text=True).splitlines()]
    with sqlite3.connect(':memory:') as db:
        db.execute('CREATE TABLE actual(id TEXT, base INTEGER, effective INTEGER, as_of INTEGER, applies INTEGER)');db.executemany('INSERT INTO actual VALUES (?,?,?,?,?)',observed)
        for row in rows:
            got=db.execute('SELECT base,effective,applies FROM actual WHERE id=? AND as_of=?',(row['id'],row['as_of'])).fetchone()
            if row['present']=='0': assert got is None,row
            else:
                expected=(int(row['base']),int(row['effective']),int(row['applies']))
                assert got==expected,(row,got)
                assert got[2]==db.execute('SELECT ? >= ?', (int(row['as_of']),int(row['effective']))).fetchone()[0]
        assert db.execute('SELECT count(DISTINCT id) FROM actual').fetchone()[0]==8
print(f'Actual Rust Part 29 registry and SQLite agree on {len(rows)} vectors')
