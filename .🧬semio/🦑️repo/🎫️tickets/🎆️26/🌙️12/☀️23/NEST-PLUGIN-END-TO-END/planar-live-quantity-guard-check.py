from pathlib import Path
import json
import re
import sqlite3
import subprocess
import tempfile

plugin = Path('✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d')
fixture = json.loads(next(plugin.rglob('live-quantity-guard.json')).read_text())

def production(owner):
    path = next(p for p in plugin.rglob('🦀️.rs') if p.parent.name.endswith(f'set-{owner}-quantity'))
    source = path.read_text()
    record = re.search(r'pub struct Set\w+Quantity \{.*?\n\}', source, re.S)[0]
    record = re.sub(r'^    #\[value.*?\n', '', record, flags=re.M)
    name = f'Set{owner.title()}Quantity'
    constructor = re.search(r'    pub fn from_snapshot\(.*?\n    \}', source, re.S)[0]
    check = source.split('        let conflict = || ', 1)[1].split('        let mut next =', 1)[0]
    return f'''{record}
impl {name} {{
{constructor}
    fn check(&self, base: &Nest2dSnapshot) -> Result<(), Nest2dRefusal> {{
        let conflict = || {check}
        Ok(())
    }}
}}
'''

code = '''
#![allow(private_interfaces)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Nest2dInstanceKey { part_id: String, copy: u32 }
#[derive(Clone, Debug, PartialEq, Eq)]
struct Nest2dPlacement { part_id: String, stock_id: String, copy: u32, stock_copy: u32 }
impl Nest2dPlacement {
    fn key(&self) -> Nest2dInstanceKey { Nest2dInstanceKey { part_id: self.part_id.clone(), copy: self.copy } }
}
struct Quantity { quantity: u32 }
struct Nest2dSnapshot { row: Quantity, placements: Vec<Nest2dPlacement>, waiting_reservations: Vec<Nest2dInstanceKey> }
struct Nest2dRefusal;
impl Nest2dRefusal { fn new(_: &str, _: &str, _: &str, _: String) -> Self { Self } }
impl std::fmt::Debug for Nest2dRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str("refused") }
}
fn part<'a>(base: &'a Nest2dSnapshot, _: &str) -> Option<&'a Quantity> { Some(&base.row) }
fn stock<'a>(base: &'a Nest2dSnapshot, _: &str) -> Option<&'a Quantity> { Some(&base.row) }
fn validate_quantity(_: &str, quantity: u32) -> Result<(), Nest2dRefusal> {
    if quantity > 0 { Ok(()) } else { Err(Nest2dRefusal) }
}
mod support {
    pub fn missing_part(_: &str) -> super::Nest2dRefusal { super::Nest2dRefusal }
    pub fn missing_stock(_: &str) -> super::Nest2dRefusal { super::Nest2dRefusal }
}
PART
STOCK
fn main() {
    let a: Vec<_> = std::env::args().skip(1).collect();
    let initial: u32 = a[1].parse().unwrap();
    let quantity = a[2].parse().unwrap();
    let mut base = Nest2dSnapshot { row: Quantity { quantity: initial }, placements: vec![], waiting_reservations: vec![] };
    let part = SetPartQuantity::from_snapshot(&base, "row".into(), quantity).unwrap().unwrap();
    let stock = SetStockQuantity::from_snapshot(&base, "row".into(), quantity).unwrap().unwrap();
    let copy = if a[3] == "retained" { 0 } else { initial - 1 };
    let row = Nest2dPlacement { part_id: "row".into(), stock_id: "row".into(), copy, stock_copy: copy };
    match a[3].as_str() {
        "placed" | "retained" => base.placements.push(row),
        "reserved" => base.waiting_reservations.push(row.key()),
        "none" => (),
        _ => panic!("unknown peer"),
    }
    let valid = if a[0] == "part" { part.check(&base).is_ok() } else { stock.check(&base).is_ok() };
    println!("{valid}");
}
'''.replace('\nPART\n', production('part')).replace('\nSTOCK\n', production('stock'))
generated = Path(__file__).parent / '🗑️generated'
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as scratch, sqlite3.connect(':memory:') as oracle:
    source = Path(scratch) / 'probe.rs'
    binary = Path(scratch) / 'probe'
    source.write_text(code)
    subprocess.run(['rustup', 'run', 'stable', 'rustc', '--edition', '2021', str(source), '-o', str(binary)], check=True)
    oracle.execute('create table peer(copy integer, reservation integer)')
    for case in fixture['cases']:
        initial = fixture['initial']
        quantity = fixture[case['quantity']]
        oracle.execute('delete from peer')
        peer = case['peer']
        if peer != 'none':
            oracle.execute('insert into peer values (?, ?)', (0 if peer == 'retained' else initial - 1, peer == 'reserved'))
        accepted = oracle.execute(
            'select not exists(select 1 from peer where ? < ? and copy >= ? and (reservation = 0 or ? = ?))',
            (quantity, initial, quantity, case['owner'], 'part')
        ).fetchone()[0]
        actual = subprocess.check_output([str(binary), case['owner'], str(initial), str(quantity), peer], text=True)
        assert json.loads(actual) == bool(accepted) == case['accepted'], (case, actual)
print('Nine 2D quantity guard and peer-change cases agree with SQLite')
