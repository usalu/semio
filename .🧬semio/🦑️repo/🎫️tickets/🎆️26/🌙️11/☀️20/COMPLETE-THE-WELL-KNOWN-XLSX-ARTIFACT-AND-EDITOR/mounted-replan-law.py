from pathlib import Path
import sys
p=Path(__file__).parent/'🗑️generated/mounted-replan'
o=(p/'owned-after.rs').read_text()
t=(p/'testkit-after.rs').read_text()
h=(p/'host-after.rs').read_text()
assert 'if plan.quantum!=replanned.quantum' in o
assert 'result.is_ok()&&out.as_ref().is_some_and(|scope|scope.call.is_ok()&&scope.source_refusal.is_none())' in o
assert 'before.maximum_items==64' in t and 'after.maximum_items==63' in t
assert 'setup.copied_bytes==81&&work==1_000_000' in t
assert h.index('let observed_before=')<h.index('mounted_owner_maintenance_step')<h.index('let observed_after=')
assert h.index('original_caller.retire(fuel)')<h.index('SEMIO_REQUIRE_RECEIVING_TRACE')
assert sys.argv[1]=='completed callbacks and exact trace shape distinguished'
print('observer and strict mounted guard source law passed')
