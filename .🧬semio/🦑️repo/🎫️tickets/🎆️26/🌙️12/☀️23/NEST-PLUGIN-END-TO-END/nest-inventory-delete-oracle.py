from pathlib import Path
import json
import sqlite3

plugin = Path('✏️s/🔌️plugins/🪺️nest')
fixture = json.loads(next(plugin.rglob('live-inventory-delete.json')).read_text())
with sqlite3.connect(':memory:') as oracle:
    oracle.executescript('''
        create table inventory(id text, label text);
        create table placements(part text, stock text, position real);
        create table waiting(part text, copy integer);
        insert into inventory values ('part','original'), ('stock','original');
        insert into placements values ('part','stock',0.0);
    ''')
    for case in fixture['cases']:
        target = case['target']
        def affected_rows():
            kind = oracle.execute('select * from inventory where id = ?', (target,)).fetchall()
            placements = oracle.execute(f'select * from placements where {target} = ?', (target,)).fetchall()
            waiting = oracle.execute('select * from waiting where part = ?', (target,)).fetchall()
            return kind, placements, waiting
        expected = affected_rows()
        oracle.execute('savepoint peer')
        change = case['changed']
        if change == 'kind':
            oracle.execute('update inventory set label = ? where id = ?', ('peer', target))
        elif change == 'placement':
            oracle.execute('update placements set position = 10.0')
        elif change == 'reservation':
            oracle.execute("insert into waiting values ('part',1)")
        assert (expected == affected_rows()) == case['allowed'], case
        oracle.execute('rollback to peer')
        oracle.execute('release peer')
print(f"{len(fixture['cases'])} inventory deletion cases agree with the SQLite affected-row oracle")


import subprocess
import tempfile

artifact = next(folder for folder in plugin.rglob('◻️2d') if folder.is_dir())
mutations = next(folder for folder in artifact.rglob('🧬️mutations') if any(folder.rglob('kind-restore.rs')))
guard = next(mutations.rglob('kind-restore.rs')).read_text()
owner = guard[guard.index('#[derive(Clone, Copy)]'):guard.index('    pub(crate) fn counterpart_sources')] + '}'
check = guard[guard.index('pub(crate) fn check_delete'):guard.index('pub(crate) fn admit')]
def production_delete(kind):
    directory = next(folder for folder in mutations.iterdir() if folder.name.endswith(f'delete-{kind.lower()}'))
    leaf = (directory / '🦀️.rs').read_text()
    capture = leaf[leaf.index(f'pub struct Delete{kind}'):leaf.index('impl<Op> MutationKind')]
    capture = '\n'.join(line for line in capture.splitlines() if not line.strip().startswith('#[value'))
    diff = (directory / '🔺️diff/🦀️.rs').resolve()
    return f'pub mod delete_{kind.lower()} {{ use crate::schema::snapshot::*; {capture}\n #[path = "{diff.as_posix()}"] pub mod diff; }}'
source_text = r'''
#![allow(dead_code, unused_imports)]
pub mod schema {
    pub mod snapshot {
        #[derive(Clone, Debug, Default, PartialEq)] pub struct Nest2dPart { pub id: String, pub label: String }
        #[derive(Clone, Debug, Default, PartialEq)] pub struct Nest2dStock { pub id: String, pub label: String }
        #[derive(Clone, Debug, PartialEq)] pub struct Nest2dPlacement { pub part_id: String, pub stock_id: String, pub copy: u32, pub x: u32 }
        #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)] pub struct Nest2dInstanceKey { pub part_id: String, pub copy: u32 }
        impl Nest2dPlacement { pub fn key(&self) -> Nest2dInstanceKey { Nest2dInstanceKey { part_id: self.part_id.clone(), copy: self.copy } } }
        #[derive(Clone, Debug, Default)] pub struct Nest2dSnapshot {
            pub parts: Vec<Nest2dPart>, pub stock: Vec<Nest2dStock>, pub placements: Vec<Nest2dPlacement>,
            pub waiting_reservations: Vec<Nest2dInstanceKey>,
        }
        #[derive(Debug)] pub struct Nest2dRefusal;
        impl Nest2dRefusal { pub fn new(_: &str, _: &str, _: &str, _: impl AsRef<str>) -> Self { Self } }
        pub fn part<'a>(base: &'a Nest2dSnapshot, id: &str) -> Option<&'a Nest2dPart> { base.parts.iter().find(|row| row.id == id) }
        pub fn stock<'a>(base: &'a Nest2dSnapshot, id: &str) -> Option<&'a Nest2dStock> { base.stock.iter().find(|row| row.id == id) }
        pub const NEST_2D_INVARIANT: &str = "mutation.conflict";
    }
    pub use crate::mutations;
}
pub mod mutations {
    pub mod support {
        use crate::schema::snapshot::Nest2dRefusal;
        pub fn missing_part(_: &str) -> Nest2dRefusal { Nest2dRefusal }
        pub fn missing_stock(_: &str) -> Nest2dRefusal { Nest2dRefusal }
    }
    pub mod kind_restore { use crate::schema::snapshot::*; OWNER CHECK }
    DELETE_PART
    DELETE_STOCK
}
mod standards {
    pub mod v1 {
        pub mod subsets {
            pub mod any { pub use crate::schema; }
        }
    }
}
use crate::{mutations::*, schema::snapshot::*};
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let part_id = String::from("part");
    let stock_id = String::from("stock");
    let source = Nest2dSnapshot {
        parts: vec![Nest2dPart { id: part_id.clone(), label: "original".into() }],
        stock: vec![Nest2dStock { id: stock_id.clone(), label: "original".into() }],
        placements: vec![Nest2dPlacement { part_id: part_id.clone(), stock_id: stock_id.clone(), copy: 0, x: 0 }],
        waiting_reservations: Vec::new(),
    };
    let part = delete_part::DeletePart::from_snapshot(&source, part_id.clone()).unwrap();
    let stock = delete_stock::DeleteStock::from_snapshot(&source, stock_id).unwrap();
    let mut current = source;
    match (args[0].as_str(), args[1].as_str()) {
        ("part","kind") => current.parts[0].label = "peer".into(),
        ("stock","kind") => current.stock[0].label = "peer".into(),
        (_,"placement") => current.placements[0].x = 10,
        (_,"reservation") => current.waiting_reservations.push(Nest2dInstanceKey { part_id, copy: 1 }),
        (_,"unchanged") => (),
        _ => panic!("unknown case"),
    }
    let result = if args[0] == "part" { delete_part::diff::successor(&part, &current) }
        else { delete_stock::diff::successor(&stock, &current) };
    print!("{}", result.is_ok());
}
'''
for marker, code in [('OWNER', owner), ('CHECK', check), ('DELETE_PART', production_delete('Part')), ('DELETE_STOCK', production_delete('Stock'))]:
    source_text = source_text.replace(marker, code)
generated = Path(__file__).parent / '🗑️generated'
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as scratch:
    directory = Path(scratch)
    source = directory / 'check.rs'
    source.write_text(source_text)
    binary = directory / 'check'
    subprocess.run(['rustup', 'run', 'stable', 'rustc', '--edition', '2021', str(source), '-o', str(binary)], check=True)
    for case in fixture['cases']:
        actual = subprocess.check_output([str(binary), case['target'], case['changed']], text=True)
        assert actual == json.dumps(case['allowed']), (case, actual)
print('Both production deletion constructors and successor functions pass all shared cases')
