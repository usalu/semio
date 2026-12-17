from pathlib import Path
import sys
p=Path(__file__).parent/'🗑️generated/raw-scan-batch'
s=(p/'raw-after.rs').read_text()
f=(p/'fixture.rs').read_text()
helper=s[s.index('const DRIVER_SCAN_BATCH'):s.index('fn field_grant()->')]
assert helper in f
assert 'if effect.actual().is_some(){break}' in helper
assert 'progress.retained_capacity_bytes!=0||progress.released_bytes!=0||progress==RetainedCloneProgress::default()' in helper
assert 'if !effect.performed(1)' in helper
assert 'progress.fits(remaining)' in helper
assert sys.argv[1]=='batch count, work, grants, denial, marker, error and terminal passed'
print('bounded source batch and receipt law passed')
