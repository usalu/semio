#!/usr/bin/env python3
"""🛋️ The `sessions` state part and the `view_get` facet that shows it, into the build copy, after the targets step:
python3 apply.py, `--root .` for the live tree (safe to run twice; --list prints the touched files). Nothing is written unless every anchor fits."""
import os, re, shutil, sys

os.chdir('/Users/ueli/Documents/semio')
COPY = sys.argv[sys.argv.index('--root') + 1] + '/' if '--root' in sys.argv else '.cache/native-mcp/src/'
M = '🧰️framework/🛍️products/💻️os/🔨️modules/'
I = M + '🔌️plugin/🧵️instance/🔌️plugin-app-impl/'
IMPL = I + '🦀️.rs'
VIEW = M + '🌉️mcp/🎥️view/🦀️.rs'
SCHEMA = M + '🌉️mcp/🧬️schema/🎥️view-tool-schemas/🦀️.rs'
CARGO = M + '🔌️plugin/🧵️instance/📦️packages/🦀️rust/Cargo.toml'
NEW = [I + '🛋️sessions/🦀️.rs']
if '--list' in sys.argv:
    print('\n'.join([IMPL, VIEW, SCHEMA, CARGO] + NEW))
    sys.exit()
writes, problems = {}, []


def edit(path, old, new, done):
    text = writes[path] if path in writes else open(COPY + path, encoding='utf-8').read()
    if done in text:
        return
    if text.count(old) != 1:
        problems.append(f'{path}: {text.count(old)} matches of {old[:90]!r}')
        return
    writes[path] = text.replace(old, new)


edit(IMPL, '#[path = "🕹️ephemeral-interaction/🦀️.rs"]', '#[path = "🛋️sessions/🦀️.rs"]\nmod sessions;\n#[path = "🕹️ephemeral-interaction/🦀️.rs"]', 'mod sessions;')
edit(IMPL, '            "config" => json(self.stores.config_store.snapshot_json())?.into_bytes(),', '            "sessions" => self.sessions_part().into_bytes(),\n            "config" => json(self.stores.config_store.snapshot_json())?.into_bytes(),', '"sessions" =>')
edit(VIEW, '("draft", AppCommand::ReadDraftState)]', '("draft", AppCommand::ReadDraftState), ("sessions", AppCommand::ReadDecodedState { query: json!({ "part": "sessions" }) })]', '"part": "sessions"')
edit(SCHEMA, 'pub const VIEW_FACETS: [&str; 7] = ["view", "selection", "config", "windowConfigs", "draft", "verbs", "targets"];', 'pub const VIEW_FACETS: [&str; 8] = ["view", "selection", "config", "windowConfigs", "draft", "verbs", "targets", "sessions"];', '"sessions"')
edit(CARGO, 'semio-framework-tool-run = { workspace = true }\n', 'semio-framework-tool-run = { workspace = true }\nsemio-framework-time-travel = { workspace = true }\n', 'semio-framework-time-travel')
if problems:
    sys.exit('\n'.join(problems))
for path, text in writes.items():
    open(COPY + path, 'w', encoding='utf-8').write(text)
    print('wrote', path)
for path in NEW:
    os.makedirs(os.path.dirname(COPY + path), exist_ok=True)
    if os.path.exists(COPY + path) and os.path.samefile(path, COPY + path):
        continue
    shutil.copyfile(path, COPY + path)
    print('copied', path)
