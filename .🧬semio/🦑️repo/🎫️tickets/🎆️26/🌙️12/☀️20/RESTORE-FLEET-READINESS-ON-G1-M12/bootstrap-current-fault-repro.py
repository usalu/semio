"""🔬 Reproduce publication primitive hazards without deleting scratch preimages."""
import errno
import hashlib
import json
import os
from pathlib import Path
import stat
import tempfile

ticket=Path(__file__).parent
source=Path.cwd()/'🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🔄️native/📤️publication/🦀️.rs'
data=source.read_bytes()
if hashlib.sha256(data).hexdigest()!='e10d95f207edf6fa8cd92999e32a2ac01561086c883376de084e1d2bc21047b5': raise ValueError('source changed')
text=data.decode();start=text.index('pub fn publish_bootstrap(');end=text.index('\n/// 🛡️ The source digests',start);body=text[start:end]
if body.count('fs::hard_link(&payload, &file)')!=1 or body.count('super::mark(&file)')!=1 or body.count('let renamed = fs::rename(&temporary, &target);')!=1 or body.count('let _ = fs::remove_dir_all(&aside);')!=1: raise ValueError('source anchors changed')
root=Path(tempfile.mkdtemp(prefix='br-',dir=ticket/'🗑️generated'))
payload=root/'payload';alias=root/'alias';payload.write_bytes(b'peer-payload');os.chmod(payload,0o600);before=stat.S_IMODE(payload.stat().st_mode)
os.link(payload,alias);os.chmod(alias,0o755);after=stat.S_IMODE(payload.stat().st_mode)
assert before==0o600 and after==0o755 and alias.stat().st_ino==payload.stat().st_ino
target=root/'target';target.mkdir();(target/'keep').write_bytes(b'existing');original=(target/'keep').stat().st_ino
stage=root/'stage';stage.mkdir();(stage/'new').write_bytes(b'new')
aside=root/'aside';os.rename(target,aside)
target.mkdir();(target/'keep').write_bytes(b'competitor')
try: os.rename(stage,target)
except OSError as error:
    if error.errno not in (errno.EEXIST,errno.ENOTEMPTY): raise
else: raise AssertionError('replacement unexpectedly succeeded')
assert (aside/'keep').read_bytes()==b'existing' and (aside/'keep').stat().st_ino==original
assert (target/'keep').read_bytes()==b'competitor' and (stage/'new').read_bytes()==b'new'
print(json.dumps({'hardlinkChangedSourceMode':True,'replacementFailed':True,'originalAtUnconditionallyRemovedAside':True,'actualAsidePreserved':True,'root':str(root)}))
