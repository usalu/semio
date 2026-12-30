"""🧷 Create an unapplied workspace no-replace API candidate against exact source."""

import difflib
import hashlib
import json
from pathlib import Path

ticket = Path(__file__).parent
source = Path('🧰️framework/🔨️modules/📁️filesystem/📝️workspace/owned_file.rs')
before = source.read_bytes()
after = before.decode().rstrip('\n') + '\n\n' + (ticket / 'workspace-absent-binary.rs.txt').read_text()
if source.read_bytes() != before: raise ValueError('workspace source changed')
patch = ''.join(difflib.unified_diff(before.decode().splitlines(keepends=True), after.splitlines(keepends=True), fromfile='a/' + str(source), tofile='b/' + str(source)))
out = ticket / '🗑️generated'
(out / 'workspace-absent-binary.patch').write_text(patch)
(out / 'workspace-absent-binary-base.json').write_text(json.dumps({'baseSha256':hashlib.sha256(before).hexdigest(),'patchSha256':hashlib.sha256(patch.encode()).hexdigest()}, indent=2)+'\n')
print('workspace binary no-replace patch generated')
