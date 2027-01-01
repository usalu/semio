from pathlib import Path
import json
import re
import sqlite3
import subprocess
import tempfile

plugin = Path('✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d')
fixture_path = next(plugin.rglob('stock-quantity-commit.json'))
fixture = json.loads(fixture_path.read_text())
inspector = fixture_path.parents[2] / '🦀️.rs'
inspector_text = inspector.read_text()
identity = inspector_text[inspector_text.index("    let field = entries.iter()"):inspector_text.index("    let (mut control, trigger)")]
binding = re.search(r'let \(mut control, trigger\): .*? = (match .*?\n    \});', inspector_text, re.S)[1]
binding = binding.replace('(input.into(), ui::Trigger::Change)', '(None, "change")')
binding = binding.replace('(input.commit(text_value("blur")?).into(), ui::Trigger::Commit)', '(Some("blur"), "commit")')
binding = binding.replace('(input.commit(text_value(ui::UI_EXPECTED_VALUE_COMMIT)?).into(), ui::Trigger::Commit)', '(Some(ui::UI_EXPECTED_VALUE_COMMIT), "commit")')
prune = {}
for owner in ('part', 'stock'):
    source = next(path for path in plugin.rglob('🦀️.rs') if path.parent.name.endswith('set-' + owner + '-quantity'))
    prune[owner] = next(line.strip() for line in source.read_text().splitlines() if 'next.placements.retain' in line)

code = '''
mod ui { pub enum InputKind { Number, Text } pub const UI_EXPECTED_VALUE_COMMIT: &str = "blurExpected"; }
struct Placement { part_id: &'static str, stock_id: &'static str, copy: u32, stock_copy: u32 }
struct Snapshot { placements: Vec<Placement> }
struct Edit { id: &'static str, quantity: u32 }
impl Edit {
    fn prune_part(&self, next: &mut Snapshot) { PRUNE_PART }
    fn prune_stock(&self, next: &mut Snapshot) { PRUNE_STOCK }
}
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let entries = [("field", "quantity")];
    let action = if args[0] == "stock" { "change-stock" } else { "change-part" };
    IDENTITY
    let kind = ui::InputKind::Number;
    let (commit, trigger) = BINDING;
    println!("{trigger}/{}", commit.unwrap_or("none"));
    let mut next = Snapshot { placements: args[3].split(',').map(|copy| {
        let copy = copy.parse().unwrap();
        Placement { part_id: "part", stock_id: "stock", copy, stock_copy: copy }
    }).collect() };
    let drafts: Vec<u32> = args[2].split(',').map(|draft| draft.parse().unwrap()).collect();
    let values = if trigger == "change" { &drafts[..] }
        else if args[1] == "escape" { &[] }
        else { &drafts[drafts.len()-1..] };
    for quantity in values {
        match args[0].as_str() {
            "part" => Edit { id: "part", quantity: *quantity }.prune_part(&mut next),
            "stock" => Edit { id: "stock", quantity: *quantity }.prune_stock(&mut next),
            _ => panic!("unknown owner"),
        }
    }
    println!("{values:?}");
    println!("{:?}", next.placements.iter().map(|row| row.copy).collect::<Vec<_>>());
}
'''.replace('IDENTITY', identity).replace('BINDING', binding).replace('PRUNE_PART', prune['part']).replace('PRUNE_STOCK', prune['stock'])

def csv(values):
    return ','.join(map(str, values))

generated = Path(__file__).parent / '🗑️generated'
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as scratch, sqlite3.connect(':memory:') as oracle:
    source = Path(scratch) / 'probe.rs'
    binary = Path(scratch) / 'probe'
    source.write_text(code)
    subprocess.run(['rustup', 'run', 'stable', 'rustc', '--edition', '2021', str(source), '-o', str(binary)], check=True)
    oracle.execute('create table placement (copy integer primary key)')
    for case in fixture['cases']:
        oracle.execute('delete from placement')
        oracle.executemany('insert into placement values (?)', ((copy,) for copy in fixture['placementCopies']))
        if case['gesture'] != 'escape':
            oracle.execute('delete from placement where copy >= ?', (case['drafts'][-1],))
        reference = [copy for (copy,) in oracle.execute('select copy from placement order by copy')]
        assert reference == case['remainingCopies'], case
        for owner in ('part', 'stock'):
            law, values, remaining = subprocess.check_output(
                [str(binary), owner, case['gesture'], csv(case['drafts']), csv(fixture['placementCopies'])], text=True
            ).splitlines()
            assert (law, json.loads(values), json.loads(remaining)) == (
                'commit/' + fixture['commit'], case['values'], reference
            ), (owner, case, law, values, remaining)
print('Both 2D quantity bindings and production pruning expressions agree with SQLite across eight cases')
