#!/usr/bin/env python3
"""⚖️ No agent-visible action whose payload requires a field its declared arguments do not hold: python3 check.py
[--root <tree>] [--json] [--before-build | --after-build]. A hit whose source declares the field (through the manifest's own
helpers) is named "descriptor older than its source": a warning with
--before-build, when no descriptor has been generated from that source yet, an error otherwise (after the descriptors are generated again it is a real gap). Static: command payload structs against the argument ids of the editor descriptors."""
import json, os, re, sys

args = sys.argv[1:]
HERE = os.path.dirname(os.path.abspath(__file__))
os.chdir(args[args.index('--root') + 1] if '--root' in args else '/Users/ueli/Documents/semio')
PLUGINS = '✏️s/🔌️plugins'
sources = {}
for root, _, files in os.walk(PLUGINS):
    if '🧪️' in root or '🧫️' in root or 'node_modules' in root:
        continue
    for name in files:
        if name.endswith('.rs'):
            sources.setdefault(root.split('/')[2], []).append(os.path.join(root, name))
text = {plugin: {} for plugin in sources}


def bodies_of(plugin):
    """🌊️ The sources of one plugin, one file at a time; only the manifest files that declare arguments are kept."""
    for path in sources[plugin]:
        if os.path.getsize(path) <= 2_000_000:
            with open(path, encoding='utf-8', errors='replace') as handle:
                yield path, handle.read()


def camel(name):
    head, *rest = name.split('_')
    return head + ''.join(part.title() for part in rest)


STRUCTS, ROUTES, ARGS = {}, {}, {}
for plugin in text:
    for path, body in bodies_of(plugin):
        held_before = len(ARGS)
        for m in re.finditer(r'((?:#\[[^\n]*\]\n)*)pub struct (\w+)\s*\{([^}]*)\}', body):
            STRUCTS.setdefault((plugin, m.group(2)), []).append((path, m.group(1), m.group(3)))
        for m in re.finditer(r'"(\w+)"\s+as\s+"[\w-]+"\s*=>\s*(?:(\w+)::)?(\w+)', body):
            ROUTES.setdefault((plugin, m.group(1)), []).append((path, m.group(2), m.group(3)))
        # manifests that build their arguments in a helper declare them as match arms
        for arm in re.finditer(r'((?:"\w+"\s*\|\s*)*"\w+")\s*=>\s*(vec!\[[^\n]*)', body):
            for action in re.findall(r'\w+', arm.group(1)):
                ARGS.setdefault((plugin, action), []).append((path, arm.group(2)))
        for start in re.finditer(r'\.(?:action|command)_args\(\s*"(\w+)"', body):
            depth, at = 1, body.index('(', start.start()) + 1
            while depth and at < len(body):
                depth += {'(': 1, ')': -1}.get(body[at], 0)
                at += 1
            ARGS.setdefault((plugin, start.group(1)), []).append((path, body[start.end():at]))
        if 'with_args' in body or '_args(' in body or len(ARGS) != held_before:
            text[plugin][path] = body


def struct_of(plugin, module, name, near):
    found = list(STRUCTS.get((plugin, name), []))
    if not found:
        return None
    found.sort(key=lambda row: -len(os.path.commonpath([row[0], near])))
    attributes, body = found[0][1], found[0][2]
    required, pending = [], []
    for line in body.split('\n'):
        line = line.strip()
        if line.startswith('#['):
            pending.append(line)
            continue
        for part in re.finditer(r'pub (\w+)\s*:\s*([\w:]+(?:\s*<.*>)?)', line):
            optional = part.group(2).startswith(('Option<', 'std::option::Option<', 'core::option::Option<')) or any('default' in attribute for attribute in pending) or 'value(default' in attributes
            renamed = next((m.group(1) for attribute in pending for m in [re.search(r'rename\s*=\s*"([^"]+)"', attribute)] if m), None)
            if not optional:
                required.append((renamed or camel(part.group(1)), part.group(2).replace(' ', '')))
        pending = []
    return required


def rust_declared(plugin, kind, action):
    """📜️ Argument ids the manifest sources of this artifact declare for `action` (the descriptor may be older)."""
    ids = set()
    for path, block in ARGS.get((plugin, action), []):
        if kind not in path and not (len(path.split('/')) > 4 and kind.endswith(path.split('/')[4].split('\ufe0f')[-1])):
            continue
        ids |= {key.split('.')[0] for key in re.findall(r'ActionArgDef::shared\(\s*"([\w.]+)"', block)}
        ids |= set(re.findall(r'ActionArgDef::(?!shared)\w+\(\s*"(\w+)"', block))
    return ids


def source_declares(plugin, action, field):
    """🧶️ The manifest file whose declaration of `action` reaches the literal `field` through its own helpers, else None."""
    for path, block in ARGS.get((plugin, action), []):
        body, queue, seen = text[plugin][path], [block], set()
        while queue:
            piece = queue.pop()
            if f'"{field}"' in piece:
                return path
            for name in set(re.findall(r'\b([a-z_][a-z0-9_]*)\(', piece)) - seen:
                seen.add(name)
                queue += [found.group(1) for found in re.finditer(r'\blet %s\s*=([^\n]*)' % name, body)]
                queue += [found.group(1) for found in re.finditer(r'\bfn %s\b[^{]*\{((?:[^{}]|\{[^{}]*\})*)\}' % name, body)]
    return None


exempt = json.load(open(os.path.join(HERE, 'exemptions.json'), encoding='utf-8'))
violations = []
for folder in sorted(os.listdir('🌎️hub/🧩️compositions')):
    descriptor = f'🌎️hub/🧩️compositions/{folder}/🧩️component/🔣️.json'
    if not os.path.exists(descriptor):
        continue
    manifest = json.load(open(descriptor, encoding='utf-8'))['manifest']
    plugin = next((p for p in text if p.endswith(folder.lstrip('️') ) or p.split('️')[-1] == folder.split('️')[-1]), None)
    if plugin is None:
        continue
    for app in manifest['apps']:
        if app.get('role') != 'editor':
            continue
        kind = app['dialect']['artifactKind'].split('.')[-1]
        for item in app.get('commands', []) + app.get('actions', []):
            if (item.get('semantics') or {}).get('audience') in ('chrome', 'input'):
                continue
            declared = {arg['id'] for arg in item.get('args', [])}
            routes = sorted(ROUTES.get((plugin, item['id']), []), key=lambda row: kind not in row[0])
            # a camera verb without any argument cannot be used, however its handler reads the call
            if item['id'] == 'setCamera' and not (declared | rust_declared(plugin, kind, 'setCamera')):
                violations.append({'app': app['id'], 'action': 'setCamera', 'missing': ['camera'], 'types': {'camera': 'hand-decoded'}, 'declared': [], 'struct': None, 'path': descriptor, 'audience': None, 'kind': item.get('kind'), 'palette': None})
                continue
            if not routes or kind not in routes[0][0]:
                continue
            path, module, struct = routes[0]
            required = struct_of(plugin, module, struct, path)
            held = declared | rust_declared(plugin, kind, item['id'])
            if any(item['id'].startswith(prefix) for prefix in exempt['actions']):
                continue
            missing = [field for field, _ in required or [] if field not in held and field not in exempt['fields'] and not held & set(exempt['bridged'].get(field, []))]
            types = {field: shape for field, shape in required or [] if field in missing}
            missing = [field for field in missing if field not in exempt['optional'].get(f"{app['dialect']['artifactKind'].split('.')[-1]} {item['id']}", [])]
            sources_of = [source_declares(plugin, item['id'], field) for field in missing]
            stale = bool(missing) and all(sources_of)
            if missing:
                violations.append({'stale': stale, 'app': app['id'], 'action': item['id'], 'missing': missing, 'types': types, 'declared': sorted(declared), 'struct': struct, 'path': path, 'audience': (item.get('semantics') or {}).get('audience'), 'kind': item.get('kind'), 'palette': item.get('inPalette')})
before = '--before-build' in args
errors = [row for row in violations if not (before and row.get('stale'))]
if '--json' in args:
    print(json.dumps(violations, ensure_ascii=False, indent=1))
else:
    for row in violations:
        note = ' (descriptor older than its source)' if row.get('stale') else ''
        print('warning:' if row not in errors else 'error:', row['app'], row['action'], ','.join(row['missing']) + note)
    print(len(errors), 'agent-visible actions require a field they do not declare, in', len({row['app'] for row in errors}), 'editors;', len(violations) - len(errors), 'warnings')
sys.exit(1 if errors else 0)
