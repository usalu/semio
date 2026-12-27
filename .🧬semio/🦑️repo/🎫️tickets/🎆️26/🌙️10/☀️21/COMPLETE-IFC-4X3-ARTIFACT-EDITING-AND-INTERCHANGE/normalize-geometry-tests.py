from pathlib import Path

root = Path(__file__).resolve().parents[7]
folder = root / '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/🧪️tests'
files = ['gltf-normals.test.ts', 'mapping.test.ts', 'csg-round.test.ts', 'normal-matrix.test.ts', 'faceted-brep.test.ts', 'csg-block.test.ts', 'surface.test.ts', 'polygonal-neutral.test.ts', 'tfs-admission.test.ts', 'tfs-writer.test.ts']
import re
for name in files:
    path = folder / name
    text = path.read_text(encoding='utf-8')
    if "import { pinnedTextHash }" in text:
        continue
    lines = text.splitlines(keepends=True)
    changed = False
    for i, line in enumerate(lines):
        if not any(marker in line for marker in ('pinned independent', 'contract is unchanged', 'closed and pinned', 'input contract', 'physical inputs', 'explicit physical contract', 'independent provenance', 'pins the existing32', 'csg-round-cases.json')):
            continue
        lines[i], count = re.subn(r"createHash\('sha256'\)\.update\(await readFile\((new URL\([^\n]*?\))\)\)\.digest\('hex'\)", r'await pinnedTextHash(\1)', line)
        changed |= count > 0
    if not changed:
        raise ValueError(name)
    path.write_text("import { pinnedTextHash } from './pinned-text-hash.ts';\n" + ''.join(lines), encoding='utf-8')
