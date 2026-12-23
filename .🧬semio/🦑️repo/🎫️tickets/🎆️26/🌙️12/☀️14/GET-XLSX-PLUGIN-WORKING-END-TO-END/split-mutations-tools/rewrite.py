"""Points users of moved items at the owning crates and adds their dependencies.
Usage: python3 -I rewrite.py <out-stage> <tree>...   (later trees override earlier ones and the live tree)"""
import json, os, re, shutil, sys

R = '/Users/ueli/Documents/semio'
S = '/private/tmp/claude-501/s/738254330466/scratchpad/split-mutations'
OUT, TREES = sys.argv[1], sys.argv[2:]
X = '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx'
B = X + '/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base'
M = B + '/🧬️schema/🧬️mutations'
AGG = 'semio_s_artifact_stdio_xlsx_base_mutations'
TAIL = 'standards::v_ecma_376::subsets::base::schema::mutations'
P = f'{AGG}::{TAIL}'
PREFIX = 'semio_s_artifact_stdio_xlsx_base_'
OWNER = {m: PREFIX + c for m, c in json.load(open(S + '/tools/owners.json')).items()}
SPECIAL = {
    'recalculation::xlsx_breaks_table_header': OWNER['data_region'] + '::data_region::headers::xlsx_breaks_table_header',
    'recalculation::ArrayCreationPreview': OWNER['canonical_edit'] + '::canonical_edit::ArrayCreationPreview',
    'recalculation::ArrayAnchorPlacement': OWNER['canonical_edit'] + '::canonical_edit::ArrayAnchorPlacement',
    'set_array_anchor::inverse_transfer': '@::array_anchor_inverse',
    'calculation_properties::plan_full_calculation_on_load': '@::plan_full_calculation_on_load',
    'calculation_properties::plan_array_calculation_on_load': '@::plan_array_calculation_on_load',
    'root_edits_diff': PREFIX + 'mutation_plan::root_edits_diff',
    'line_edit::xlsx_line_mutation': '@::xlsx_line_mutation',
    'annotations::moved': '@::moved_annotation_mutations',
    'sheet_rules::transfer_mutations': '@::sheet_rule_transfer_mutations',
    'sheet_rules::replace': '@::sheet_rules_mutation',
}

def effective(path):
    for tree in reversed(TREES):
        p = f'{tree}/{path}'
        if os.path.exists(p):
            return p
    return f'{R}/{path}'

def read(path):
    return open(effective(path), encoding='utf-8').read()

def listing(top, suffix):
    found = set()
    for base in [R] + TREES:
        for d, ds, fs in os.walk(f'{base}/{top}'):
            ds[:] = [x for x in ds if x not in ('target', 'node_modules', '🗑️generated')]
            found |= {os.path.relpath(f'{d}/{f}', base) for f in fs if f.endswith(suffix)}
    return sorted(found)

def split_top(text):
    out, depth, cur = [], 0, ''
    for ch in text:
        depth += {'{': 1, '}': -1}.get(ch, 0)
        if ch == ',' and depth == 0:
            out.append(cur)
            cur = ''
        else:
            cur += ch
    return [x.strip() for x in out + [cur] if x.strip()]

def flatten(tree, prefix=''):
    tree = tree.strip()
    brace = tree.find('{')
    if brace < 0:
        path, _, alias = tree.partition(' as ')
        return [(prefix + re.sub(r'\s+', '', path), alias.strip())]
    head = prefix + re.sub(r'\s+', '', tree[:brace])
    return [leaf for part in split_top(tree[brace + 1:tree.rfind('}')]) for leaf in flatten(part, head)]

def render(leaves):
    trie = {}
    for path, alias in leaves:
        node = trie
        for segment in path.split('::'):
            node = node.setdefault(segment, {})
        node.setdefault('', set()).add(alias)
    def emit(name, node):
        results = []
        for alias in sorted(node.get('', ())):
            results.append(name + (f' as {alias}' if alias else ''))
        children = [(k, v) for k, v in node.items() if k]
        if not children:
            return results
        parts = [x for k, v in children for x in emit(k, v)]
        if results:
            parts = ['self' + x[len(name):] for x in results] + parts
            results = []
        return [f'{name}::{parts[0]}' if len(parts) == 1 and not parts[0].startswith('self') else f'{name}::{{{", ".join(parts)}}}']
    return [x for k, v in trie.items() for x in emit(k, v)]

USE = re.compile(r'(?ms)^([ \t]*)((?:#\[[^\n]*\]\s+)?)((?:pub(?:\([^)]*\))? )?)use ([^;]+);')

def aliases_of(text):
    found = {}
    for m in USE.finditer(text):
        for path, alias in flatten(m.group(4)):
            path = path.removesuffix('::self')
            if path == P or path == 'crate::' + TAIL:
                found[alias or 'mutations'] = path
            elif alias:
                found[alias] = None
    return found

def moved(rest, home):
    """The new path of `<mutations>::rest`, or None when it stays."""
    for old, new in SPECIAL.items():
        if rest == old or rest.startswith(old + '::'):
            return new.replace('@', home) + rest[len(old):]
    head = rest.split('::')[0]
    if head in OWNER:
        return f'{OWNER[head]}::{rest}'
    return None

FORMULA = PREFIX + 'formula'
FORMULA_PATH = rf'(?<![\w:])(?:(?:\w+::)*xlsx_model::|(?:\w+::)*schema::)?vocabulary::formula\b|(?<![\w:])(?:{PREFIX}vocabulary|(?:\w+::)+vocabulary)::formula\b'

ARRAY_ANCHOR = PREFIX + 'array_anchor'
ANCHOR_PATH = rf'(?<![\w:])(?:(?:\w+::)*xlsx_model::|(?:\w+::)*schema::|{PREFIX}vocabulary::|(?:\w+::)+)?(?:vocabulary::)?\b(?=array_anchor(?:_lexemes|_input|_backing|_funding)?\b)'

def formula(path):
    path = re.sub(FORMULA_PATH, FORMULA, path)
    return re.sub(rf'(?<![\w:])(?:(?:\w+::)+vocabulary|{PREFIX}vocabulary|vocabulary)::(?=array_anchor(?:_lexemes|_input|_backing|_funding)?\b)', ARRAY_ANCHOR + '::', path)

def rewrite(text, known, in_aggregate):
    text = rewrite_formula(text)
    return rewrite_module_paths(rewrite_mutations(text, known, in_aggregate), in_aggregate)

def rewrite_module_paths(text, in_aggregate):
    """Moved items reached through an imported module name."""
    home = 'crate::' + TAIL if in_aggregate else P
    for old, new in SPECIAL.items():
        if '::' in old:
            text = re.sub(rf'(?<![\w:]){old}\b', new.replace('@', home), text)
    return text

def rewrite_formula(text):
    def statement(m):
        indent, attribute, visibility, tree = m.groups()
        leaves = flatten(tree)
        changed = [(formula(p), a) for p, a in leaves]
        if changed == leaves:
            return m.group(0)
        changed = [(p, a if a or p.split('::')[-1] == q.split('::')[-1] else q.split('::')[-1]) for (p, a), (q, _) in zip(changed, leaves)]
        return f'\n{indent}'.join(f'{attribute}{visibility}use {x};' for x in render(changed)).join([indent, ''])
    text = USE.sub(statement, text)
    return formula(text)

def rewrite_mutations(text, known, in_aggregate):
    local = aliases_of(text)
    names = {a: p for a, p in {**known, **local}.items() if p}
    prefixes = [P] + (['crate::' + TAIL] if in_aggregate else []) + sorted(names, key=len, reverse=True)
    def target(path):
        for prefix in prefixes:
            for head in ([prefix, 'super::' + prefix, 'super::super::' + prefix] if prefix in names else [prefix]):
                if path.startswith(head + '::'):
                    return moved(path[len(head) + 2:], 'crate::' + TAIL if in_aggregate else P)
        return None
    def statement(m):
        indent, attribute, visibility, tree = m.groups()
        leaves = flatten(tree)
        changed = [(target(p) or p, a) for p, a in leaves]
        if changed == leaves:
            return m.group(0)
        changed = [(p, a if a or p.split('::')[-1] == q.split('::')[-1] else q.split('::')[-1]) for (p, a), (q, _) in zip(changed, leaves)]
        return f'\n{indent}'.join(f'{attribute}{visibility}use {x};' for x in render(changed)).join([indent, ''])
    text = USE.sub(statement, text)
    alternatives = [re.escape(P)] + ([re.escape('crate::' + TAIL)] if in_aggregate else []) + [rf'(?:super::)*(?<![\w:]){re.escape(a)}' for a in names]
    pattern = re.compile(rf'(?<![\w])(?:{"|".join(alternatives)})::(\w+(?:::\w+)*)')
    def qualified(m):
        new = moved(m.group(1), 'crate::' + TAIL if in_aggregate else P)
        return new if new else m.group(0)
    parts = re.split(r'(^[ \t]*(?:pub(?:\([^)]*\))? )?use [^;]+;)', text, flags=re.M)
    text = ''.join(p if i % 2 else pattern.sub(qualified, p) for i, p in enumerate(parts))
    globs = re.search(rf'(?m)^([ \t]*)use (?:{re.escape(P)}|crate::{re.escape(TAIL)})::\*;', text)
    if globs:
        bound = {(a or p.split('::')[-1]) for m in USE.finditer(text) for p, a in flatten(m.group(4))}
        needed = [f'use {OWNER[n]}::{n};' for n in OWNER if n not in bound and re.search(rf'(?<![\w.:]){n}::', text)]
        if re.search(r'(?<![\w.:])root_edits_diff\(', text) and 'root_edits_diff' not in bound:
            needed.append(f'use {PREFIX}mutation_plan::root_edits_diff;')
        if needed:
            text = text[:globs.end()] + ''.join(f'\n{globs.group(1)}{line}' for line in needed) + text[globs.end():]
    return text

def emit(path, new):
    for root in ('base', 'tree'):
        target = f'{OUT}/{root}/{path}'
        os.makedirs(os.path.dirname(target), exist_ok=True)
        if root == 'base':
            original = [t for t in TREES[:-1] if os.path.exists(f'{t}/{path}')] or os.path.exists(f'{R}/{path}')
            if original and not os.path.exists(target):
                shutil.copyfile(f'{original[-1]}/{path}' if isinstance(original, list) else f'{R}/{path}', target)
        else:
            open(target, 'w', encoding='utf-8').write(new)

OWN_FOLDERS = {p.split('/')[0] for p in [os.path.relpath(x, M) for x in listing(M, '.rs')]}
SPLIT = {'🪢️kinds', '🧾️plan', '🔁️calculation-properties', '🧭️canonical-edit', '🗃️data-region', '📐️line-edit', '🖼️drawings', '📌️annotations', '🚦️sheet-rules'}
sources = listing('✏️s/🔌️plugins/🗄️stdio', '.rs') + listing('🌎️hub/🧩️compositions/🗄️stdio', '.rs')
texts = {p: read(p) for p in sources}
known = {}
for text in texts.values():
    for alias, path in aliases_of(text).items():
        known[alias] = path if alias not in known or known[alias] == path else None
for path, text in texts.items():
    in_aggregate = path.startswith(M + '/') or path.startswith((B + '/🚪️io/💾️binary/🧬️mutations/', B + '/🚪️io/📝️text/🧬️mutations/'))
    mine = {a: p for a, p in known.items() if p and a in ('xlsx_mutations', 'data_region_mutations')}
    new = rewrite(text, mine, in_aggregate)
    if new != text:
        emit(path, new)

# dependencies
def closure(lib):
    seen, queue = set(), [(lib, True)]
    while queue:
        path, root = queue.pop()
        if path in seen or not os.path.exists(effective(path)):
            continue
        seen.add(path)
        text = read(path)
        here = os.path.dirname(path)
        inner = here if root or path.endswith('/mod.rs') else os.path.splitext(path)[0]
        stack, depth, attribute = [], 0, None
        for line in text.split('\n'):
            code = line.split('//')[0]
            found = re.search(r'#\[(?:cfg_attr\([^)]*\), *)?path *= *"([^"]*)"', code)
            if found:
                attribute = found.group(1)
            declared = re.search(r'\bmod (\w+) *(;|\{)', code)
            if declared:
                base = stack[-1][1] if stack else None
                name = declared.group(1)
                if declared.group(2) == ';':
                    if attribute is not None:
                        queue.append((os.path.normpath(os.path.join(base or here, attribute)), False))
                    else:
                        for candidate in (f'{base or inner}/{name}.rs', f'{base or inner}/{name}/mod.rs'):
                            queue.append((os.path.normpath(candidate), False))
                else:
                    nested = os.path.normpath(os.path.join(base or here, attribute)) if attribute is not None else os.path.join(base or inner, name)
                    stack.append((depth, nested))
                attribute = None
            bare = re.sub(r'"(\\.|[^"\\])*"|\'.\'', '', code)
            depth += bare.count('{') - bare.count('}')
            while stack and depth <= stack[-1][0]:
                stack.pop()
    return seen

crates = {}
for manifest in listing('✏️s/🔌️plugins/🗄️stdio', 'Cargo.toml') + listing('🌎️hub/🧩️compositions/🗄️stdio', 'Cargo.toml'):
    text = read(manifest)
    name = re.search(r'(?m)^name = "([^"]+)"', text)
    if name and '[package]' in text:
        crates[name.group(1).replace('-', '_')] = (manifest, text)
new_crates = {PREFIX + c for c in ['array_anchor', 'formula', 'mutation_plan', 'canonical_edit', 'data_region', 'line_edit', 'cell_formats', 'drawings', 'sheet_annotations']}
NEW_PATH = {PREFIX + c: (B + f'/🧬️schema/🗣️vocabulary/🧮️{c.replace("_", "-")}/📦️packages/🦀️rust') if c in ('formula', 'array_anchor') else f'{M}/{f}/📦️packages/🦀️rust' for c, f in {'array_anchor': '', 'formula': '', 'mutation_plan': '🧾️plan', 'canonical_edit': '🧭️canonical-edit', 'data_region': '🗃️data-region', 'line_edit': '📐️line-edit', 'cell_formats': '🎨️set-cell-formats', 'drawings': '🖼️drawings', 'sheet_annotations': '🚦️sheet-rules'}.items()}
report = {}
for name, (manifest, text) in crates.items():
    if name in (PREFIX + 'formula', PREFIX + 'array_anchor') or '📕️' not in manifest and 'xlsx' not in manifest.lower():
        continue
    only_formula = name in new_crates or name == AGG
    package = os.path.dirname(manifest)
    lib = re.search(r'(?ms)^\[lib\]\n.*?^path = "([^"]+)"', text)
    roots = [os.path.normpath(os.path.join(package, lib.group(1) if lib else 'src/lib.rs'))]
    tests = [os.path.normpath(os.path.join(package, p)) for p in re.findall(r'(?ms)^\[\[(?:test|bench|example|bin)\]\]\n.*?^path = "([^"]+)"', text)]
    def used(roots):
        body = ''.join(re.sub(r'(?m)^\s*//.*$', '', read(p)) for r in roots for p in closure(r))
        return {c for c in new_crates if re.search(rf'\b{c}\b', body) and (not only_formula or c in (PREFIX + 'formula', PREFIX + 'array_anchor'))}
    normal = used(roots)
    extra = used(tests) - normal
    lines = {}
    for section, wanted in (('dependencies', normal), ('dev-dependencies', extra)):
        rows = [f'{c.replace("_", "-")} = {{ path = {json.dumps(os.path.relpath(NEW_PATH[c], package), ensure_ascii=False)} }}' for c in sorted(wanted) if not re.search(rf'(?m)^{c.replace("_", "-")} *=', text)]
        if rows:
            lines[section] = rows
    if not lines:
        continue
    new = text
    for section, rows in lines.items():
        header = f'[{section}]\n'
        new = new.replace(header, header + '\n'.join(rows) + '\n', 1) if header in new else new.rstrip('\n') + f'\n\n{header}' + '\n'.join(rows) + '\n'
    emit(manifest, new)
    report[name] = {k: [r.split(' =')[0] for r in v] for k, v in lines.items()}
json.dump(report, open(f'{OUT}/dependencies.json', 'w'), indent=1, ensure_ascii=False)
