from pathlib import Path
import argparse
import json
import re
import sqlite3
import subprocess
import tomllib
from tempfile import TemporaryDirectory

parser = argparse.ArgumentParser()
parser.add_argument('--source-only', action='store_true')
options = parser.parse_args()

workspace = Path.cwd()
production = Path(__file__).parent
owner = next((workspace / '✏️s/🔌️plugins/📐️cad').rglob('🕹️interaction/🧮️edits/🦀️.rs'))
source = owner.read_text(encoding='utf-8')
enum = re.search(r'(?m)^pub(?:\(super\))? enum EditProgress \{[\s\S]*?^\}', source)[0]
method = re.search(r'(?m)^    pub(?:\(super\))? fn progress\(&self\) -> Option<EditProgress> \{[\s\S]*?^    \}', source)[0]
producer = f'''pub mod edits {{
    {enum}
    struct KernelProgress {{ done: usize, total: usize }}
    impl KernelProgress {{
        fn progress(&self) -> &Self {{ self }}
    }}
    enum Work {{
        Start,
        Boolean {{ sets: [Vec<()>; 2], loaded: [Vec<()>; 2], taken: [usize; 2] }},
    }}
    pub struct EditJob {{ running: Option<KernelProgress>, work: Work }}
    impl EditJob {{
        {method}
        pub fn probe(running: Option<(usize, usize)>, sets: [usize; 2], loaded: [usize; 2], taken: [usize; 2]) -> Self {{
            Self {{
                running: running.map(|(done, total)| KernelProgress {{ done, total }}),
                work: Work::Boolean {{ sets: sets.map(|n| vec![(); n]), loaded: loaded.map(|n| vec![(); n]), taken }},
            }}
        }}
        pub fn initial() -> Self {{ Self {{ running: None, work: Work::Start }} }}
    }}
}}'''
fixture = json.loads((production / 'fixtures/interaction-progress.json').read_text(encoding='utf-8'))
with sqlite3.connect(':memory:') as oracle:
    measured_rows = oracle.execute('''
        SELECT CASE
            WHEN json_type(value, '$.running') = 'array'
                THEN json_insert(json_extract(value, '$.running'), '$[2]', 'kernel')
            WHEN (SELECT sum(value) FROM json_each(law.value, '$.loaded')) =
                 (SELECT sum(value) FROM json_each(law.value, '$.taken'))
                THEN json_array(
                    (SELECT sum(value) FROM json_each(law.value, '$.taken')),
                    (SELECT sum(json_array_length(value)) FROM json_each(law.value, '$.sets')),
                    'loading')
            END
        FROM json_each(?) AS law ORDER BY law.key
    ''', (json.dumps(fixture),)).fetchall()

rows = []
for row, (measurement,) in zip(fixture, measured_rows, strict=True):
    running, sets, loaded, taken = (row[key] for key in ('running', 'sets', 'loaded', 'taken'))
    if measurement is None:
        measured = None
    else:
        done, total, phase = json.loads(measurement)
        measured = [phase, done, total]
    assert measured == row['expected'], row
    input_kernel = f'Some(({running[0]}, {running[1]}))' if running else 'None'
    expected = 'None' if measured is None else f'Some(("{measured[0]}", {measured[1]}, {measured[2]}))'
    rows.append(f'assert_eq!(observe(&EditJob::probe({input_kernel}, {list(map(len, sets))}, {loaded}, {taken})), {expected});')
consumer = '''use edits_probe::edits::{EditJob, EditProgress};
fn observe(job: &EditJob) -> Option<(&'static str, usize, usize)> {
    job.progress().map(|progress| match progress {
        EditProgress::LoadingSolids { done, total } => ("loading", done, total),
        EditProgress::Kernel { done, total } => ("kernel", done, total),
    })
}
fn main() {
    assert_eq!(observe(&EditJob::initial()), None);
''' + '\n'.join(rows) + '\n}'
if options.source_only:
    interaction = owner.parent.parent
    commits = interaction / '🏁️commits'
    manifest = tomllib.loads((interaction / '📦️packages/🦀️rust/Cargo.toml').read_text(encoding='utf-8'))
    assert 'semio-s-artifact-cad-cad-interaction-commits' in manifest['dependencies']
    assert 'pub mod edits;' in (commits / '🦀️.rs').read_text(encoding='utf-8')
    assert enum.startswith('pub enum ')
    assert method.lstrip().startswith('pub fn ')
    assert (interaction / '🔮️result/🦀️.rs').read_text(encoding='utf-8').count('job.progress()') == 2
    print(f'Commit crate visibility and both result call sites verified. {len(rows)} fixture rows match the independent SQLite reference.')
    raise SystemExit(0)

generated = production.parent / '🗑️generated'
generated.mkdir(exist_ok=True)
with TemporaryDirectory(dir=generated, prefix='progress-') as name:
    scratch = Path(name)
    (scratch / 'owner.rs').write_text(producer, encoding='utf-8')
    (scratch / 'consumer.rs').write_text(consumer, encoding='utf-8')
    rustc = ['repo', 'tools', 'exec', '--light', 'rustc', '--', '--edition=2024']
    library = scratch / 'libedits_probe.rlib'
    subprocess.run([*rustc, '--crate-name=edits_probe', '--crate-type=rlib', str(scratch/'owner.rs'), '-o', str(library)], check=True)
    executable = scratch / 'consumer.exe'
    subprocess.run([*rustc, '--extern', f'edits_probe={library}', str(scratch/'consumer.rs'), '-o', str(executable)], check=True)
    subprocess.run([executable], check=True)
print(f'{len(rows)} wire-neutral progress cases match Rust across two crates and the independent SQLite reference')
