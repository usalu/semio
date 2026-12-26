#!/usr/bin/env python3
"""🤝️ One shared declaration per argument many editors require and did not declare: a data file (id, shape, EN and DE label
and description), the `ActionArgDef::shared` table generated from it, and one `action_args` call per action in its manifest:
python3 apply.py [--root <tree>] [--check] (safe to run twice). Which actions is what `args-law/check.py` finds."""
import json, os, re, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
args = sys.argv[1:]
ROOT = args[args.index('--root') + 1] if '--root' in args else '/Users/ueli/Documents/semio'
found = json.loads(subprocess.run([sys.executable, os.path.join(HERE, '../args-law/check.py'), '--root', ROOT, '--json'], capture_output=True, text=True).stdout)
os.chdir(ROOT)
ARG = '🧰️framework/🔨️modules/🛂️manifest/🧮️arg-schema/'
DATA = ARG + '🤝️shared-arguments/🔣️.json'
RUST = ARG + '🤝️shared-arguments/🦀️.rs'
DEFINITION = ARG + '🧾️action-arg-definition/🦀️.rs'
INCLUDE = '\ninclude!("../🤝️shared-arguments/🦀️.rs");\n'
SHAPES = {'String': 'text', 'f64': 'number', 'u32': 'integer', 'u64': 'integer', 'usize': 'integer', 'i32': 'integer', 'i64': 'integer', 'bool': 'boolean', 'Vec<String>': 'textList', 'Vec<f64>': 'numberList', 'Vec<[f64;2]>': 'pointList', 'Vec<u32>': 'integerList', 'Vec<[f32;3]>': 'vector3List', 'Viewport2d': 'viewport2d', 'store::Viewport2d': 'viewport2d', 'NoteCamera': 'viewport2d', 'WriterCamera': 'viewport2d', 'store::Viewport3dOrbit': 'orbit', 'Viewport3dOrbit': 'orbit', 'ShootingCamera': 'orbit'}
labels = {row[0]: row[1:] for row in (line.rstrip('\n').split('\t') for line in open(os.path.join(HERE, 'labels.tsv'), encoding='utf-8')) if len(row) == 5}
table = json.load(open(DATA, encoding='utf-8'))['arguments'] if os.path.exists(DATA) else []
known = {(row['id'], row['shape']) for row in table}

sources = {}
for root, _, files in os.walk('✏️s/🔌️plugins'):
    if '🧪️' in root or '🧫️' in root:
        continue
    for name in files:
        if name.endswith('.rs'):
            sources[os.path.join(root, name)] = None


def read(path):
    if sources[path] is None:
        sources[path] = open(path, encoding='utf-8', errors='replace').read()
    return sources[path]


for field, shape in json.load(open(os.path.join(HERE, 'extra.json'), encoding='utf-8')):
    if (field, shape) not in known:
        en, de, en_text, de_text = labels[field]
        table.append({'id': field, 'shape': shape, 'label': {'en': en, 'de': de}, 'description': {'en': en_text, 'de': de_text}})
        known.add((field, shape))
changed, unplaced, unlabelled, placed = set(), [], set(), {}
done = set()
for row in found:
    parts = row['path'].split('/')
    owner = (parts[2], parts[4] if len(parts) > 4 else '', row['action'])
    if owner in done:
        continue
    done.add(owner)
    rows = []
    for field in row['missing']:
        shape = SHAPES.get(row['types'][field], 'any')
        if field not in labels:
            unlabelled.add(field)
            continue
        if (field, shape) not in known:
            en, de, en_text, de_text = labels[field]
            table.append({'id': field, 'shape': shape, 'label': {'en': en, 'de': de}, 'description': {'en': en_text, 'de': de_text}})
            known.add((field, shape))
        rows.append(f'semio_plugin::ActionArgDef::shared("{field}.{shape}")')
    if not rows:
        continue
    candidates = [path for path in sources if path.split('/')[2] == owner[0] and path.split('/')[4:5] == [owner[1]] and '✏️editor' in path]
    action = re.escape(row['action'])
    existing = [(path, m) for path in candidates for m in [re.search(r'\.action_args\(\s*"%s"\s*,\s*vec!\[' % action, read(path))] if m]
    anchors = [(path, m) for path in candidates for m in [re.search(r'\n([ \t]*)\.action_interactive_job\(\s*"%s"' % action, read(path))] if m]
    if existing:
        path, match = existing[0]
        body = read(path)
        sources[path] = body[:match.end()] + ''.join(entry + ', ' for entry in rows) + body[match.end():]
    elif anchors and not row['declared']:
        path, match = anchors[0]
        body = read(path)
        sources[path] = body[:match.start()] + f'\n{match.group(1)}.action_args("{row["action"]}", vec![{", ".join(rows)}])' + body[match.start():]
    else:
        unplaced.append(f'{row["app"]} {row["action"]} ({"declared elsewhere" if row["declared"] else "no anchor"})')
        continue
    changed.add(path)
    placed[row['action']] = placed.get(row['action'], 0) + 1

writes = {path: sources[path] for path in changed}
if table:
    table.sort(key=lambda row: (row['id'], row['shape']))
    text = json.dumps({'version': 1, 'arguments': table}, ensure_ascii=False, indent=2) + '\n'
    if not os.path.exists(DATA) or open(DATA, encoding='utf-8').read() != text:
        writes[DATA] = text
    quoted = lambda value: json.dumps(value, ensure_ascii=False)
    number = 'ArgSchema::number(None, None, None, {})'
    build = {
        'text': 'Self::text(id, label)', 'number': 'Self::number(id, label)', 'integer': f'Self::with_schema(id, label, {number.format("true")})',
        'boolean': 'Self::toggle(id, label)', 'textList': 'Self::text_list(id, label)', 'any': 'Self::any(id, label)',
        'numberList': f'Self::with_schema(id, label, ArgSchema::Array {{ items: Box::new({number.format("false")}), min_items: None, max_items: None }})',
        'pointList': f'Self::with_schema(id, label, ArgSchema::Array {{ items: Box::new(ArgSchema::Array {{ items: Box::new({number.format("false")}), min_items: Some(2), max_items: Some(2) }}), min_items: None, max_items: None }})',
        'integerList': f'Self::with_schema(id, label, ArgSchema::Array {{ items: Box::new({number.format("true")}), min_items: None, max_items: None }})',
        'vector3List': f'Self::with_schema(id, label, ArgSchema::Array {{ items: Box::new(ArgSchema::Array {{ items: Box::new({number.format("false")}), min_items: Some(3), max_items: Some(3) }}), min_items: None, max_items: None }})',
        'vector3': 'Self::vector(id, label, 3)',
        'perspective': 'Self::object(id, label, vec![Self::vector("position", LocalizedLabel::native("Position", "Position"), 3).required(), Self::vector("target", LocalizedLabel::native("Target", "Ziel"), 3).required(), Self::number("fov", LocalizedLabel::native("Field of View", "Sichtfeld")).required()])',
        'cadCamera': 'Self::object(id, label, vec![Self::vector("position", LocalizedLabel::native("Position", "Position"), 3).required(), Self::vector("target", LocalizedLabel::native("Target", "Ziel"), 3).required(), Self::number("zoom", LocalizedLabel::native("Zoom", "Zoom")).required(), Self::number("fov", LocalizedLabel::native("Field of View", "Sichtfeld")).required(), Self::text("projection", LocalizedLabel::native("Projection", "Projektion")).required()])',
        'cameraPose': 'Self::object(id, label, vec![Self::number("x", LocalizedLabel::native("X", "X")), Self::number("y", LocalizedLabel::native("Y", "Y")), Self::vector("position", LocalizedLabel::native("Position", "Position"), 3), Self::vector("target", LocalizedLabel::native("Target", "Ziel"), 3), Self::vector("up", LocalizedLabel::native("Up", "Oben"), 3), Self::number("zoom", LocalizedLabel::native("Zoom", "Zoom"))])',
        'viewport2d': 'Self::object(id, label, vec![Self::number("x", LocalizedLabel::native("X", "X")).required(), Self::number("y", LocalizedLabel::native("Y", "Y")).required(), Self::number("zoom", LocalizedLabel::native("Zoom", "Zoom")).required()])',
        'orbit': 'Self::object(id, label, vec![Self::vector("position", LocalizedLabel::native("Position", "Position"), 3).required(), Self::vector("target", LocalizedLabel::native("Target", "Ziel"), 3).required(), Self::number("zoom", LocalizedLabel::native("Zoom", "Zoom")).required(), Self::vector("up", LocalizedLabel::native("Up", "Oben"), 3)])',
    }
    arms = ''.join(f'            "{row["id"]}.{row["shape"]}" => ("{row["id"]}", "{row["shape"]}", {quoted(row["label"]["en"])}, {quoted(row["label"]["de"])}, {quoted(row["description"]["en"])}, {quoted(row["description"]["de"])}),\n' for row in table)
    shapes = ''.join(f'            "{shape}" => {code},\n' for shape, code in build.items() if shape != 'any')
    rust = f'''// 🤝️ Generated from 🔣️.json by the shared-arguments script; edit the data, not this file.
impl ActionArgDef {{
    /// 🤝️ The one required declaration of an argument many editors share, by `<id>.<shape>` of 🤝️shared-arguments/🔣️.json.
    pub fn shared(key: &str) -> Self {{
        let (id, shape, en, de, en_text, de_text) = match key {{
{arms}            _ => unreachable!("undeclared shared argument {{key}}"),
        }};
        let label = LocalizedLabel::native(en, de);
        match shape {{
{shapes}            _ => Self::any(id, label),
        }}
        .required()
        .describe(LocalizedLabel::native(en_text, de_text))
    }}
}}
'''
    if not os.path.exists(RUST) or open(RUST, encoding='utf-8').read() != rust:
        writes[RUST] = rust
    definition = open(DEFINITION, encoding='utf-8').read()
    if INCLUDE not in definition:
        writes[DEFINITION] = definition.replace('use super::*;\n', 'use super::*;\n' + INCLUDE, 1)
if '--check' in args:
    sys.exit(f'not applied: {len(writes)} files, {sum(placed.values())} actions' if writes else None)
for path, value in writes.items():
    os.makedirs(os.path.dirname(path), exist_ok=True)
    open(path, 'w', encoding='utf-8').write(value)
print(f'{len(writes)} files written, {sum(placed.values())} actions declared, {len(table)} shared arguments')
print('unplaced', len(unplaced), unplaced[:40])
if unlabelled:
    print('no label yet:', sorted(unlabelled))
