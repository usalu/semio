import csv
import json
from pathlib import Path
import subprocess

ticket = Path(__file__).parent
manifest = Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805')
fixture = next(manifest.rglob('native-field-length.json'))
corpus = json.loads(fixture.read_text())
basis = (ticket / 'vdi35-parser-witness.py').read_text()
exec(basis[:basis.index('main = ')], globals())
main = r'''
fn main() {
    let mut text = String::new();
    std::io::stdin().read_to_string(&mut text).unwrap();
    let max_field_length = std::env::args().nth(1).unwrap().parse().unwrap();
    match parse_native_text(&text, SecurityLimits { max_records: 100_000, max_field_length }) {
        Ok(_) => println!("accepted"),
        Err(NormError::InvalidValue { field, .. }) if field == "field_length" => println!("field_length"),
        Err(error) => panic!("unexpected diagnostic: {:?}", error),
    }
}
'''
generated = ticket / '🗑️generated'
generated.mkdir(exist_ok=True)
path = generated / 'vdi-field-witness.rs'
binary = generated / 'vdi-field-witness'
admission = ['repo', 'capacity', 'run', '--memory=768', '--cpu=1', '--']
path.write_text(stubs + bsn + '\n' + parser + main)
try:
    subprocess.run(admission + ['repo', 'tools', 'exec', '--light', 'rustup', '--', 'run', 'stable', 'rustc', '--crate-name', 'vdi_field_witness', str(path), '-o', str(binary)], check=True)
    for row in corpus['cases']:
        fields = csv.reader(row['text'].splitlines(), delimiter=';')
        accepted = all(len(field.encode('utf-8')) <= corpus['maxBytes'] for line in fields for field in line)
        assert accepted == row['accept'], row['id']
        result = subprocess.run(admission + [str(binary), str(corpus['maxBytes'])], input=row['text'], text=True, capture_output=True, check=True)
        expected = 'accepted' if accepted else 'field_length'
        assert expected in result.stdout.splitlines(), (row['id'], expected, result.stdout)
        print(row['id'], expected)
finally:
    path.unlink(missing_ok=True)
    binary.unlink(missing_ok=True)
