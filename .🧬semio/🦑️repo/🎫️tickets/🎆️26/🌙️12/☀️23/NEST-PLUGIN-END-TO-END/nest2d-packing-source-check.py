from pathlib import Path
import hashlib
import json
import subprocess
import tempfile

root = Path.cwd()
scope = next(root.glob('✏️s/*/🪺️nest/*/◻️2d/*/*/*/*/✏️editor')).parent
preparation = scope / '🧬️schema/📸️snapshot/🔏️packing-source/🦀️.rs'
hash_module = root / '🧰️framework/🔨️modules/🔏️hash/🦀️.rs'
fixture_path = scope / '🧬️schema/💡️inferences/🔄️conversion/🧪️tests/🧫️fixtures/problem-setup.json'
document = json.loads(fixture_path.read_text())
documents = [document, dict(document, parts=[], stock=[], placements=[{"partId":"échelle","x":2.5,"y":0}], waitingReservations=[{"partId":"échelle","copy":1}])]
cases = []
for document in documents:
    sections = [document['parts'], document['stock'], [document['rules']], document['placements'], document['waitingReservations']]
    rows = [[json.dumps(row, ensure_ascii=False, sort_keys=True, separators=(',',':')) for row in section] for section in sections]
    independent = hashlib.sha256(b'semio.nest.2d.packing.v1' + bytes([0]))
    for section in rows:
        independent.update(len(section).to_bytes(8, 'big'))
        for row in section:
            encoded = row.encode()
            independent.update(len(encoded).to_bytes(8, 'big'))
            independent.update(encoded)
    vectors = ','.join('vec![' + ','.join('Row(' + json.dumps(row,ensure_ascii=False) + ')' for row in section) + ']' for section in rows)
    cases.append('(' + vectors + ',"' + independent.hexdigest() + '")')

program = r"""
extern crate self as semio_framework_value;
extern crate self as semio_framework_pack_json;
extern crate self as semio_framework_hash;
#[path = HASH]
mod hash;
pub use hash::{hex_lower,Sha256};
trait ToValue { fn canonical(&self) -> &str; }
fn to_json_string(row: &impl ToValue) -> String { row.canonical().into() }
struct Row(&'static str);
impl ToValue for Row { fn canonical(&self) -> &str { self.0 } }
struct Nest2dSnapshot { parts: Vec<Row>, stock: Vec<Row>, rules: Row, placements: Vec<Row>, waiting_reservations: Vec<Row> }
#[path = PREPARATION]
mod preparation;
fn main() {
    for (parts,stock,mut rules,placements,waiting_reservations,expected) in [CASES] {
        let snapshot = std::sync::Arc::new(Nest2dSnapshot { parts,stock,rules:rules.remove(0),placements,waiting_reservations });
        for budget in [1,2,7] {
            let mut cursor = preparation::PackingSourcePreparation::new(std::sync::Arc::clone(&snapshot));
            assert!(cursor.advance(0).is_none());
            let actual = loop { if let Some(identity)=cursor.advance(budget){break identity} };
            assert_eq!(actual,expected);
            assert!(cursor.advance(1).is_none());
        }
    }
}
"""
for token,value in [('HASH',json.dumps(str(hash_module),ensure_ascii=False)),('PREPARATION',json.dumps(str(preparation),ensure_ascii=False)),('CASES',','.join(cases))]:
    program=program.replace(token,value)
generated = Path(__file__).parent / '🗑️generated'
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix='packing-source-',dir=generated) as work:
    source, binary = Path(work)/'check.rs', Path(work)/'check'
    source.write_text(program)
    subprocess.run(['rustup','run','stable','rustc','--edition','2021','-Awarnings',str(source),'-o',str(binary)],check=True)
    subprocess.run([str(binary)],check=True)
print('Retained packing digest matches Python hashlib for supplied canonical row bytes and both empty and populated sections.')
