from pathlib import Path
import sys
r=Path(__file__).parent/'🗑️generated/ingress-success'
s=(r/'success.rs').read_text()
f=(r/'fixture.rs').read_text()
for phrase in ['resident_success_identity()','resident_success_driver_demand()','retire_resident_success_for_driver(identity','matches_success_identity(identity)','success_identity_close_demand(identity)','close_success_identity(identity,effect)','has_no_retained_custody()','context.failure.is_some()','authority.has_pending_action()','artifact_retire_leaf!(AdvanceHandoff)']:
 assert phrase in s,phrase
assert s.index('pub fn acknowledge<')<s.index('pub fn clear_metadata<')<s.index('pub fn finish<')<s.index('pub fn handoff<')
for prefix in ['fn add(','fn pay(']:
 line=next(line for line in s.splitlines() if line.startswith(prefix))
 assert line in f
assert sys.argv[1]=='success quote, overflow and paid denial passed'
print('native success identity and paid handoff source law passed')
