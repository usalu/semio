import json
from pathlib import Path
base=Path(__file__).parent / '🗑️generated' / 'paste-array-ownership'
a=(base/'array_assembler.rs').read_text(); c=(base/'packet_consumer.rs').read_text(); s=(base/'cell_depot.rs').read_text(); k=(base/'coordinator.rs').read_text()
assert a.index('if matches!(self.phase,Phase::DropDeclaration){return Ok') < a.index('let local=size_of::<Phase>()')
assert 'd.then_some(Phase::DropDeclaration)' in a and 'self.phase=Phase::DropNum(0)' in a
assert c.index('if self.array_ready(){return Ok((ConsumerStep::ArrayReady') < c.index('let local=size_of::<Phase>()')
assert 'if consumer.array_ready(){return Ok((StagingStep::ArrayReady' in s
assert 'StagingStep::ArrayReady=>PacketCoordinatorStep::ArrayReady' in k
assert all('take_accepted_array' in x for x in (c,s,k))
print(json.dumps({'coverage_to_held':'ok','paid_take_to_resume':'ok','consumer_staging_coordinator':'ok'}))
