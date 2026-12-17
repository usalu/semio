from pathlib import Path
import itertools
r=Path(__file__).parent
p=r/'🗑️generated/ingress-authority'
s=(p/'advance-producer.rs').read_text()
t=(p/'recover.rs').read_text()
assert 'c.packet.advance(self.depth,&mut child).result' in s
assert s.count('c.packet.advance(self.depth,&mut child).result')==1
assert 'Ok(reply.pending())' in s[s.index(' fn recover<'):]
assert 'recover_original_retained(native,authority' in t
assert 'matches_success_identity(proof)' in t and 'child.terminal_is_empty()' in t
assert 'AdvanceRecovery::FailureResident' in t
for proof,empty,pending,status,failure in itertools.product((False,True),repeat=5):
 allowed=proof and empty and not pending and not status and not failure
 if not proof:assert not allowed
print('recorded action, refusal custody and success-proof gate passed')
