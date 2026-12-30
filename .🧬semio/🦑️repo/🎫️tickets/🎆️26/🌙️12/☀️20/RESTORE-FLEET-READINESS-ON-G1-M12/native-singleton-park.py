"""🅿️ Generate an exact-n6 fail-closed singleton review patch in memory."""

import difflib
import hashlib
import json
from pathlib import Path

ticket = Path(__file__).parent
relative = Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛬️engine-follow/🦀️.rs')
source = ticket / '🗑️generated/n6/tree' / relative
before = source.read_bytes()
text = before.decode()

def replace(old, new):
    global text
    if text.count(old) != 1: raise ValueError(f'expected exactly one site: {old!r}')
    text = text.replace(old, new, 1)

gate = 'semio_framework_replica_engine_base::publication_held(&replica.settings().worktree)'
replace('pub fn put(replica: &mut impl Follower, path: &str, hlc: &str, sha256: &str, bytes: u64, executable: bool, budget: &Budget) -> Result<Step, Error> {\n    align_spelling(replica, path);', f'''pub fn put(replica: &mut impl Follower, path: &str, hlc: &str, sha256: &str, bytes: u64, executable: bool, budget: &Budget) -> Result<Step, Error> {{
    if {gate} {{ replica.stuck_mut().insert(path.to_owned(), (hlc.to_owned(), "held-inbound")); return Ok(Step::Skipped); }}
    align_spelling(replica, path);''')
replace('    if !restoring && settles_unchanged(replica, &target, known.as_ref(), sha256, bytes, executable) {\n        let meta', f'''    if !restoring && settles_unchanged(replica, &target, known.as_ref(), sha256, bytes, executable) {{
        if {gate} {{ replica.stuck_mut().insert(path.to_owned(), (hlc.to_owned(), "held-inbound")); return Ok(Step::Skipped); }}
        let meta''')
replace('        if same && fs::symlink_metadata(&target).is_ok_and(|meta| replica.settings().modeless || executable_of(&meta) == executable) {\n            let meta', f'''        if same && fs::symlink_metadata(&target).is_ok_and(|meta| replica.settings().modeless || executable_of(&meta) == executable) {{
            if {gate} {{ replica.stuck_mut().insert(path.to_owned(), (hlc.to_owned(), "held-inbound")); return Ok(Step::Skipped); }}
            let meta''')
replace('    let renamed = if held_replaced {', f'''    if {gate} {{ replica.stuck_mut().insert(path.to_owned(), (hlc.to_owned(), "held-inbound")); return Ok(Step::Skipped); }}
    let renamed = if held_replaced {{''')
replace('    if let Some(parent) = target.parent() { replica.durability_mut().note(parent); }\n    spelling_added', f'''    if {gate} {{ replica.stuck_mut().insert(path.to_owned(), (hlc.to_owned(), "held-inbound")); return Ok(Step::Skipped); }}
    if let Some(parent) = target.parent() {{ replica.durability_mut().note(parent); }}
    spelling_added''')
if source.read_bytes() != before: raise ValueError('staged base changed')
patch = ''.join(difflib.unified_diff(before.decode().splitlines(keepends=True), text.splitlines(keepends=True), fromfile='a/' + str(relative), tofile='b/' + str(relative)))
out = ticket / '🗑️generated'
(out / 'native-singleton-park.patch').write_text(patch)
(out / 'native-singleton-park-base.json').write_text(json.dumps({'baseSha256':hashlib.sha256(before).hexdigest(),'patchSha256':hashlib.sha256(patch.encode()).hexdigest(),'base':'n6 staged engine-follow'}, indent=2)+'\n')
print('n6 singleton park patch generated')
