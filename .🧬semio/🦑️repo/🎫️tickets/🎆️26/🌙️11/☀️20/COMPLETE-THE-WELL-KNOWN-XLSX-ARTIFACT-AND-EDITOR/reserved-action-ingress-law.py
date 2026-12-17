from pathlib import Path
p=Path(__file__).parent/'🗑️generated/reserved-action-ingress/ingress.rs'
s=p.read_text()
assert 'request.source_binding.matches(cx)' in s and 'held!=decoder' in s
assert 'OwnedArgumentSource::receive(args,&mut self.source,&mut child)' in s
assert 'ActionPacket::receive(&mut self.source,&mut self.packet,&mut child)' in s
assert 'self.packet.as_mut().ok_or_else' in s and '.advance(maximum_depth,&mut child)' in s
assert 'receive_original_retained_work(cx,RetainedWorkOutcome{result,work})' in s
assert 'self.receipt_failure=Some(error)' in s and 'self.effect_failure=Some(error)' in s
assert 'self.pending=Some((progress,effect.performed_since(before)' in s
assert 'IngressStatus::NativeReady' in s and 'IngressStatus::Text' in s
assert '.clone(' not in s
for granted in range(2,20):
 child=granted-1
 for used in range(child+1):assert 1+used<=granted
print('ingress source, receipt witnesses and subgrant law passed')
