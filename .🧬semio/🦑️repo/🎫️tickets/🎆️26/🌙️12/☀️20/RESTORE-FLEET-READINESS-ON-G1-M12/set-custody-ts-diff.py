"""🧾 Produce a review-only diff from the pinned live source without copying it."""
import difflib
import hashlib
from pathlib import Path

here = Path(__file__).parent
source = Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧳️change-sets/🟦️.ts')
raw = source.read_bytes()
if hashlib.sha256(raw).hexdigest() != '7c52e309ab0308b217206b46060719c7d59f4a4c672f3c8ebce04906cc133af9': raise ValueError('source changed')
original = raw.decode()
start = original.index('export function commitSetV1(')
end = original.index('\n/** 🔁️ The sets whose commit began', start)
candidate = (here / 'set-custody-ts-candidate.txt').read_text().rstrip()
modified = original[:start] + candidate + original[end:]
diff = ''.join(difflib.unified_diff(original.splitlines(keepends=True), modified.splitlines(keepends=True), fromfile='a/'+str(source), tofile='b/'+str(source)))
output = here / '🗑️generated/set-custody-ts-candidate.patch'
try:
    with output.open('x') as stream: stream.write(diff)
except FileExistsError:
    if output.read_text() != diff: raise ValueError('existing diff differs')
print('wrote or verified exact-base review diff:', output)
