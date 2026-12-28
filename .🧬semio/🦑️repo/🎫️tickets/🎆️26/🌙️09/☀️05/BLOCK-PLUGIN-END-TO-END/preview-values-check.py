from pathlib import Path
import json, os, sys, subprocess
root = Path(__file__).resolve().parents[7]
fixture = root / '✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep/🧪️tests/preview-values.json'
module = root / '✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep/📋️preview-values/🦀️.rs'
generated = Path(__file__).resolve().parent / '🗑️generated'
if len(sys.argv) > 1:
    subprocess.run([str(generated / ('preview-values.exe' if os.name == 'nt' else 'preview-values'))], check=True)
else:
    data = json.loads(fixture.read_text(encoding='utf-8'))
    chunks = ','.join('vec![' + ','.join(str(v) for v in row) + ']' for row in data['chunks'])
    expected = ','.join(str(v) for v in data['expected'])
    module_path = os.path.relpath(module, generated).replace(os.sep, '/')
    source = f'''#[path = "{module_path}"]
mod preview_values;
fn main() {{
    let mut values = preview_values::PreviewValues::default();
    for chunk in [{chunks}] {{ values.push_chunk(chunk); }}
    let expected = vec![{expected}];
    let mut same = preview_values::PreviewValues::default();
    same.push_chunk(expected.clone());
    assert_eq!(values, same);
    assert_eq!(values.len(), expected.len());
    assert_eq!(values.is_empty(), expected.is_empty());
    assert_eq!(values.iter().copied().collect::<Vec<_>>(), expected);
    for (i, value) in expected.iter().enumerate() {{ assert_eq!(values.get(i), Some(value)); assert_eq!(&values[i], value); }}
    assert_eq!(values.get(expected.len()), None);
    println!("{{:?}}", values.iter().copied().collect::<Vec<_>>());
}}
'''
    source_path = generated / 'preview-values.rs'
    binary = generated / ('preview-values.exe' if os.name == 'nt' else 'preview-values')
    source_path.write_text(source, encoding='utf-8')
    subprocess.run(['rustc', '--edition=2021', '-O', str(source_path), '-o', str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
