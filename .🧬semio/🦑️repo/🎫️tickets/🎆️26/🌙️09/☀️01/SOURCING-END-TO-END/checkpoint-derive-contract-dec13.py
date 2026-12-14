import re
from pathlib import Path
p = Path('🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/📸️checkpoint/🦀️.rs')
s = p.read_text()
for name in ('InstanceCheckpoint', 'TaskRestart', 'CheckpointPack'):
    head = s.split('pub struct '+name, 1)[0].rsplit('#[derive(', 1)[1]
    assert 'ToValue' in head and 'FromValue' in head, name
    assert '#[serde(deny_unknown_fields)]' in head, name
    assert '#[value(deny_unknown_fields)]' in head, name
print('all three checkpoint types declare matching strict decoder contracts')
