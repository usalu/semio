from pathlib import Path
import json
import re
import sqlite3
import subprocess
import tempfile

plugin = Path('✏️s/🔌️plugins/🪺️nest')
fixture = json.loads(next(plugin.rglob('preview-demand.json')).read_text())
code = next(
    path for path in plugin.rglob('🦀️.rs') if path.parent.name == '🧾️command-enum' and '◻️2d' in str(path)
).read_text()
start = code.index('pub enum Nest2dEditorCommand {')
enum = code[start:code.index('\nimpl protocol::OpBinary', start)]
enum = '\n'.join(line for line in enum.splitlines() if not line.strip().startswith('#[dsl'))
start = code.index('fn reads_solver_preview(')
classify = code[start:code.index('fn has_frozen_drag(', start)]
assert 'let run = if reads_solver_preview(input.command) && !has_frozen_drag(input.command, transient) {' in code
variants = {}
for match in re.finditer(r'^    ([A-Za-z0-9]+)(?: [{] ([^}]+) [}])?,$', enum, re.MULTILINE):
    name, fields = match.groups()
    if fields:
        fields = ', '.join(f'{field.split(":")[0].strip()}: Default::default()' for field in fields.split(', '))
        variants[name] = f'Nest2dEditorCommand::{name} {{ {fields} }}'
    else:
        variants[name] = f'Nest2dEditorCommand::{name}'
declared = set(fixture['authored'] + fixture['preview'])
assert variants.keys() == declared, (variants.keys() - declared, declared - variants.keys())

scene = next(path for path in plugin.rglob('🦀️.rs') if path.parent.name == '🖼️scene' and 'frozen_projection_fit' in path.read_text()).read_text()
a = scene.index('pub struct Fit {')
b = scene.index('    /// 🖼️ Canvas world position', a)
fit = scene[a:b] + '}'
a = scene.index('pub fn frozen_projection_fit(')
b = scene.index('//#endregion', a)
frozen = scene[a:b]
a = code.index('fn has_frozen_drag(')
b = code.index('pub(super) struct Nest2dCommandWork', a)
motion_gate = code[a:b]
transient = """
struct Nest2dTransient {
    drag_keys: Vec<String>, projection_stock: Vec<String>, projection_copy: Vec<u32>,
    projection_fit: Vec<f64>, projection_offsets: Vec<f64>,
}
"""
def floats(values):
    return ', '.join(f'{float(value):.1f}' for value in values)
frozen_calls = []
for number, state in enumerate(fixture['frozenCases']):
    fields = {
        'drag_keys': 'vec!["copy".into()]' if state['held'] else 'Vec::new()',
        'projection_stock': f'Vec::from({json.dumps(state["stock"])}).into_iter().map(str::to_owned).collect()',
        'projection_copy': f'vec!{state["copy"]}',
        'projection_fit': f'vec![{floats(state["fit"])}]',
        'projection_offsets': f'vec![{floats(state["offset"])}]',
    }
    inputs = ', '.join(f'{key}: {value}' for key, value in fields.items())
    command = variants[state['command']]
    frozen_calls.append(f"""
    let command = {command};
    let transient = Nest2dTransient {{ {inputs} }};
    println!("frozen-{number} {{}}", reads_solver_preview(&command) && !has_frozen_drag(&command, &transient));
    """)

statements = '\n'.join(f'println!("{name} {{}}", reads_solver_preview(&{example}));' for name, example in variants.items())
driver = (
    '#![allow(dead_code)]\n' + enum + '\n' + classify + transient + motion_gate
    + 'mod scene { use std::collections::BTreeSet; ' + fit + frozen + '}\nfn main() {\n' + statements + '\n'.join(frozen_calls) +
    '\nprintln!("cancelledPointerUp {}", reads_solver_preview(&Nest2dEditorCommand::CanvasPointerUp { x: 0.0, y: 0.0, cancelled: true }));\n}'
)
output = Path(__file__).parent / '🗑️generated'
output.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=output) as temp, sqlite3.connect(':memory:') as oracle:
    path = Path(temp)
    source = path / 'test.rs'
    source.write_text(driver)
    exe = path / 'test'
    subprocess.run(['rustup', 'run', 'stable', 'rustc', '--edition', '2021', str(source), '-o', str(exe)], check=True)
    tested = dict(line.split() for line in subprocess.check_output([str(exe)], text=True).splitlines())
    oracle.execute('create table routes(name text primary key, source text)')
    for classification in ('authored', 'preview'):
        oracle.executemany('insert into routes values (?,?)', [(name, classification) for name in fixture[classification]])
    oracle.execute('insert into routes values (?,?)', ('cancelledPointerUp', fixture['cancelledPointerUp']))
    expected = dict(oracle.execute("select name, case source when 'preview' then 'true' else 'false' end from routes"))
    for number, state in enumerate(fixture['frozenCases']):
        oracle.execute('create table sheets(stock text, copy integer)')
        oracle.executemany('insert into sheets values (?,?)', zip(state['stock'], state['copy']))
        distinct = oracle.execute('select count(*) from (select distinct stock, copy from sheets)').fetchone()[0]
        oracle.execute('drop table sheets')
        valid = oracle.execute(
            "select :command = 'CanvasPointerMove' and :held and json_array_length(:fit) = 3 and json_extract(:fit, '$[0]') > 0 and :stock = :copies and :stock = :distinct and :offsets = 2 * :stock",
            {**state, 'fit': json.dumps(state['fit']), 'stock': len(state['stock']), 'copies': len(state['copy']),
             'distinct': distinct, 'offsets': len(state['offset'])},
        ).fetchone()[0]
        assert bool(not valid) == state['reads']
        expected[f'frozen-{number}'] = str(state['reads']).lower()
    assert tested == expected, (tested.items() - expected.items(), expected.items() - tested.items())
print(f'{len(tested)} preview-demand routes agree with the SQLite reference')
