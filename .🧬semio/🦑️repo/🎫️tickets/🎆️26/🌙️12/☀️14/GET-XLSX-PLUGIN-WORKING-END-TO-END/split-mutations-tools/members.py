import json, os, sys
S = '/private/tmp/claude-501/s/738254330466/scratchpad/split-mutations'
X = '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx'
B = '🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema'
path = f'{sys.argv[1]}/tree/{X}/Cargo.toml'
if not os.path.exists(path):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    path_from = f'/Users/ueli/Documents/semio/{X}/Cargo.toml'
else:
    path_from = path
text = open(path_from, encoding='utf-8').read()
folders = ['🗣️vocabulary/🧮️formula', '🗣️vocabulary/🧮️array-anchor'] + [f'🧬️mutations/{f}' for f in ['🎨️set-cell-formats', '📐️line-edit', '🖼️drawings', '🗃️data-region', '🚦️sheet-rules', '🧭️canonical-edit', '🧾️plan']]
added = ''.join(f'    "{B}/{f}/📦️packages/🦀️rust",\n' for f in folders)
open(path, 'w', encoding='utf-8').write(text.replace('members = [\n', 'members = [\n' + added, 1))
