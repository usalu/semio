import json, os, re
S = '/private/tmp/claude-501/s/738254330466/scratchpad/split-mutations'
M = 'tree/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations'
def load(rel):
    p = f'{S}/{M}/{rel}'
    if not os.path.exists(p): p = f'{S}/eff/{rel}'
    return open(p, encoding='utf-8').read()
folders = {'plan': ['🧾️plan', '🔁️calculation-properties'], 'canonical': ['🧭️canonical-edit', '✍️set-cell', '➕️insert-cell', '🧽️remove-cell', '🔢️set-numeric-cells', '🔤️set-shared-string', '📥️insert-shared-string', '📤️remove-shared-string', '🧮️create-array-formula', '🧮️set-array-anchor', '🧮️replace-array-cells', '🧮️update-array-formula', '🔁️restore-shared-formula', '➕insert-sheet', '➖remove-sheet', '↕️move-sheet', '🏷️rename-sheet', '🔀️set-reference-places'],
 'data': ['🗃️data-region', '📋️create-table', '➖️remove-table', '↔️resize-table', '🏷️rename-table-column', '♻️restore-data-region', '🔀️reorder-rows', '🔻️set-row-filter', '🪧️rename-table', '🔁️replace-table-references', '🧮️set-calculated-column'],
 'lines': ['📐️line-edit', '➕️insert-lines', '➖️delete-lines'], 'formats': ['📐️set-sheet-layout', '🎨️set-cell-formats'], 'drawings': ['🖼️drawings', '🖼️set-sheet-drawing', '🗂️set-document-settings', '🧩️add-sheet-parts'], 'annotations': ['📌️annotations', '📌️set-annotation', '🚦️sheet-rules', '🚦️set-sheet-rules']}
everything = []
for d, _, fs in os.walk(f'{S}/eff'):
    for f in fs:
        if f.endswith('.rs'):
            rel = os.path.relpath(os.path.join(d, f), f'{S}/eff')
            if '📦️packages' not in rel: everything.append(rel)
for d, _, fs in os.walk(f'{S}/{M}/🪢️kinds'):
    everything += [f'🪢️kinds/{f}' for f in fs]
owner = lambda rel: next((c for c, ds in folders.items() if rel.split('/')[0] in ds and '🧪️tests' not in rel), 'aggregate')
def code(t):
    t = re.sub(r'(?m)//.*$', '', t)
    return re.sub(r'"(\\.|[^"\\])*"', '""', t)
texts = {rel: code(load(rel)) for rel in everything}
for crate, ds in folders.items():
    outside = {r: t for r, t in texts.items() if owner(r) != crate}
    for rel in [r for r in texts if owner(r) == crate]:
        t = texts[rel]
        private = set(re.findall(r'(?m)^\s*(?:const )?(?:unsafe )?fn (\w+)', t)) | set(re.findall(r'(?m)^(?:struct|enum|const|static|type|mod|trait) (\w+)', t))
        private |= set(re.findall(r'(?m)^\s+const (\w+):', t))
        for name in sorted(private):
            hits = []
            for r, u in outside.items():
                if re.search(rf'(\.|::){name}\b\s*(\(|::<)' if name[0].islower() else rf'::{name}\b', u) or (name[0].isupper() and re.search(rf'\b{name}\b', u) and not re.search(rf'(struct|enum|const|static|type|trait) {name}\b', u)):
                    hits.append(r)
            if hits and name not in ('new', 'label', 'target', 'diff', 'inverse', 'from', 'fmt', 'default', 'len', 'of', 'parse'):
                print(crate, rel, name, '<-', hits[:4])
    # private fields of public structs read outside
    for rel in [r for r in texts if owner(r) == crate]:
        for struct, body in re.findall(r'(?ms)^pub struct (\w+)[^{;(]*\{(.*?)^\}', texts[rel]):
            for field in re.findall(r'(?m)^    (\w+):', body):
                users = [r for r, u in outside.items() if re.search(rf'\b{struct}\b', u) and re.search(rf'\.{field}\b(?!\s*\()|\b{field}:', u)]
                if users: print('FIELD', crate, rel, struct, field, '<-', users[:3])
