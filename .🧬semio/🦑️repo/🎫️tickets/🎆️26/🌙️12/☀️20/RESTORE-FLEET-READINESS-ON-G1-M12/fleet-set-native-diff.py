"""📶 Generate an exact-base native capability-gate review diff."""
import difflib
import hashlib
from pathlib import Path

here = Path(__file__).parent
source = Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🔄️engine-refresh/📮️publish/🦀️.rs')
raw = source.read_bytes()
if hashlib.sha256(raw).hexdigest() != '00b4902c4114ee78b946ba07e477444632922280238dbe6b1dc55617e7a39de4': raise ValueError('source changed')
original = raw.decode()
start = original.index('    fn fleet_reads_sets(&self) -> bool {', original.index('impl '))
end = original.index('    fn joining_marker(', start)
replacement = (here / 'fleet-set-native-candidate.rs.txt').read_text()
modified = original[:start] + replacement + original[end:]
diff = ''.join(difflib.unified_diff(original.splitlines(keepends=True), modified.splitlines(keepends=True), fromfile='a/'+str(source), tofile='b/'+str(source)))
out = here / '🗑️generated/fleet-set-native-candidate.patch'
try:
    with out.open('x') as stream: stream.write(diff)
except FileExistsError:
    if out.read_text() != diff: raise ValueError('existing diff differs')
print(out)
