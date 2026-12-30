from pathlib import Path
import json
import re
import sqlite3
import subprocess
import tempfile

plugin = Path('✏️s/🔌️plugins/🪺️nest')
fixture = json.loads((plugin / '🧪️tests/🧫️fixtures/solver-seed.json').read_text())
fixture_seeds = [entry['typed'] for entry in fixture]
variants = {}
for path in plugin.rglob('🦀️.rs'):
    if not path.parent.name.endswith('inspection'):
        continue
    line = next((line for line in path.read_text().splitlines() if '("seed", "Seed"' in line), '')
    if line:
        kind = re.search(r', (Number|Text), rules\.seed\.to_string\(\)', line)[1]
        variants['2D' if '◻️2d' in str(path) else '3D'] = kind
assert set(variants) == {'2D', '3D'}
assert set(variants.values()) == {'Text'}, variants
generated = Path(__file__).parent / '🗑️generated'
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as scratch, sqlite3.connect(':memory:') as oracle:
    source = Path(scratch) / 'probe.rs'
    binary = Path(scratch) / 'probe'
    source.write_text('''
fn main() {
    for text in std::env::args().skip(1) {
        match text.trim().parse::<u64>() {
            Ok(number) => println!("{number}"),
            Err(_) => println!("refused"),
        }
    }
}
''')
    subprocess.run(['rustup', 'run', 'stable', 'rustc', '--edition', '2021', str(source), '-o', str(binary)], check=True)
    parsed = subprocess.check_output([str(binary), *fixture_seeds], text=True).splitlines()
    for entry, result in zip(fixture, parsed):
        reference = oracle.execute("""
            with seed(value) as (select trim(?))
            select case
                when value = '' or value glob '*[^0-9]*' then 'refused'
                when length(value) < 20 or length(value) = 20 and value <= '18446744073709551615' then value
                else 'refused'
            end from seed
        """, (entry['typed'],)).fetchone()[0]
        assert result == reference == entry['result'], (entry, result, reference)
print('Both retained seed controls preserve the unsigned 64-bit decimal contract')
