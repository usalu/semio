"""📒️ Enters the two mcp crates the build copy's workspace lacks (live has them in `workspace.members`): without the entry neither
`-p` nor `--manifest-path` can check them. Rerunnable."""
import pathlib

manifest = pathlib.Path(__file__).resolve().parents[7] / '.cache/native-mcp/src/Cargo.toml'
M = '🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/'
wanted = [M + '📨️plugin-artifact-channel/📖️folder-pair/📦️packages/🦀️rust', M + '🗂️guest-document-codec/📦️packages/🦀️rust']
text = manifest.read_text(encoding='utf-8')
missing = [name for name in wanted if '"%s"' % name not in text.split('\nexclude = [', 1)[0]]
if missing:
    start = text.index('members = [\n') + len('members = [\n')
    text = text[:start] + ''.join('    "%s",\n' % name for name in missing) + text[start:]
    manifest.write_text(text, encoding='utf-8')
print('entered %d members' % len(missing))
