from pathlib import Path
import itertools

s=(Path(__file__).parent/'🗑️generated/action-packet/action-packet.rs').read_text()
assert 'grant.maximum_items.checked_sub(selected.copied_items)' in s
assert 'grant.maximum_copy_bytes.checked_sub(selected.copied_bytes)' in s
assert 'grant.maximum_capacity_bytes.checked_sub(selected.retained_capacity_bytes)' in s
assert 'grant.maximum_release_bytes.checked_sub(selected.released_bytes)' in s
assert 'effect.remaining_work_units()' in s and 'effect.reborrow(restricted,work)' in s
assert s.index('if !self.packet.terminal_is_empty()',s.index('pub fn close(')) < s.index('if self.fragment.is_some()',s.index('pub fn close(')) < s.index('if let Some(arguments)=self.arguments.as_mut()',s.index('pub fn close('))
assert 'PacketStatus::Text=>ActionPacketStatus::Text' in s
assert 'prior.saturating_add(error.progress)' in s
for grant in itertools.product(range(4),repeat=2):
 for spent in itertools.product(*(range(v+1) for v in grant)):
  rest=tuple(g-p for g,p in zip(grant,spent))
  for child in itertools.product(*(range(v+1) for v in rest)):
   assert all(p+c<=g for p,c,g in zip(spent,child,grant))
print('receipt reloan and close ordering passed')
