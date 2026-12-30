from pathlib import Path
import difflib, hashlib, json

ticket = Path(__file__).parent
module = Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🔒️lock/🚧️publication-fence/🦀️.rs')
root = module.parent.parent / '🦀️.rs'
if module.exists():
    raise RuntimeError('new target already exists')
before = root.read_bytes()
needle = '#[path = "🩺️health/🦀️.rs"]\n'
text = before.decode()
if text.count(needle) != 1:
    raise RuntimeError('unexpected module declaration')
after = text.replace(needle, '#[path = "🚧️publication-fence/🦀️.rs"]\npub mod publication_fence;\n' + needle)
fragment = (ticket / 'native-hold-fence.rs').read_text()
if root.read_bytes() != before:
    raise RuntimeError('source changed')
patch = list(difflib.unified_diff(text.splitlines(keepends=True), after.splitlines(keepends=True), fromfile='a/' + str(root), tofile='b/' + str(root)))
patch += list(difflib.unified_diff([], fragment.splitlines(keepends=True), fromfile='/dev/null', tofile='b/' + str(module)))
out = ticket / '🗑️generated'
out.mkdir(exist_ok=True)
(out / 'native-fence.patch').write_text(''.join(patch))
(out / 'native-fence-input-sha256.json').write_text(json.dumps({str(root): hashlib.sha256(before).hexdigest(), str(ticket / 'native-hold-fence.rs'): hashlib.sha256(fragment.encode()).hexdigest()}, ensure_ascii=False, indent=2) + '\n')
print('native fence module patch generated')
