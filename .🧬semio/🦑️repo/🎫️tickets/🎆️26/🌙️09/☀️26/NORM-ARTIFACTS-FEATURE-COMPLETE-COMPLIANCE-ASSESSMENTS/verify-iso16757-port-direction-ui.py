from pathlib import Path
import json, sqlite3, subprocess
root = next(p.parent for p in Path(__file__).resolve().parents if p.name == '.🧬semio')
base = root / '✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any'
fixture = json.loads((base / '✏️editor/🧪️tests/🖐️handcrafted/port-direction.json').read_text())
source = (base / '🖐️handcrafted/🪟️windows/🔌️ports/🦀️.rs').read_text()
start = source.index('fn direction_path(')
end = source.index('\n}', start) + 2
out = Path(__file__).parent / '🗑️generated'
out.mkdir(exist_ok=True)
file = out / 'iso-direction-path.rs'
lines = ['println!("{}", direction_path(%s,%s,%d));' % (json.dumps(fixture['geometry']), json.dumps(fixture['port']), item['index']) for item in fixture['directions']]
file.write_text(source[start:end] + '\nfn main(){' + ''.join(lines) + '}\n')
subprocess.run(['/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc', str(file), '-o', str(out / 'iso-direction-path')], check=True)
actual = subprocess.check_output([str(out / 'iso-direction-path')], text=True).splitlines()
sql = sqlite3.connect(':memory:')
expected = [sql.execute("select printf('geometry.objects.%s.ports[id=%s].direction[%d]', ?, ?, ?)", (fixture['geometry'], fixture['port'], item['index'])).fetchone()[0] for item in fixture['directions']]
assert actual == expected and len(actual) == 3
print(f'{len(actual)} Rust editor paths agree with SQLite')
