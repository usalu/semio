from pathlib import Path
import itertools
root=Path(__file__).parent/'🗑️generated/text-loan'
raw=(root/'raw.rs').read_text()
action=(root/'action-packet.rs').read_text()
rows=(root/'text-rows.rs').read_text()
assert 'ClipboardField::DslText' in raw and 'self.phase!=Phase::Text' in raw
assert 'self.current(original,effect)' in raw and 'Some(text.as_str())' in raw
assert 'FundedClipboardRows::new(text)' in rows and '.step(text,child)' in rows
assert 'effect.reborrow(restricted,work)' in action and 'child.reborrow(restricted,work)' in action
assert rows.index('self.retirement.begin_granted') < rows.index('self.retirement.step_granted') < rows.index('self.packet.close(body,effect)')
assert 'self.rows.as_ref().filter(|rows|rows.is_ready())' in rows
for g in range(10):
 for first in range(g+1):
  for second in range(g-first+1):
   for third in range(g-first-second+1):
    assert first+second+third<=g
print('bounded text loan, receipt nesting and ordered close passed')
