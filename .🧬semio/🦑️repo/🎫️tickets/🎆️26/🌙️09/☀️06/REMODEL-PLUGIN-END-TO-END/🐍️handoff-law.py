#!/usr/bin/env python3
"""🎫️ Closes the metadata receiver under its Source turn and gives the handoff law the retained dispatch that production callers hold."""
import pathlib,sys
p=pathlib.Path(sys.argv[1])/'🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🎞️command/📥️custody/🛂️manifest/metadata-tests.rs'
s=p.read_text()
a=s.index('pub fn original_manifest_metadata_retains_native_view_and_every_cancel_prefix(){');b=s.index('#[doc(hidden)]',a);law=s[a:b]
if 'retain_dispatch' not in law:
    old='let mut caller=caller();let mut decoder=OriginalJobDecodeOwner::empty();'
    assert law.count(old)==1
    law=law.replace(old,'let mut caller=caller();caller.retain_dispatch().unwrap();let mut decoder=OriginalJobDecodeOwner::empty();')
    p.write_text(s[:a]+law+s[b:])

root=pathlib.Path(sys.argv[1])/'🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin'
def sub(path,old,new):
    f=root/path;s=f.read_text()
    if new in s:return
    if s.count(old)!=1:sys.exit(f"{path}: {s.count(old)} matches of {old[:80]!r}")
    f.write_text(s.replace(old,new))
S='👷️job/🛬️receiving/🏗️steps/🦀️.rs'
anchor='pub fn retired_poll(cx:&mut StepContext<\'_>,'
sub(S,anchor,"pub fn retired_receiving_poll(cx:&mut StepContext<'_>,demand:RetirementDemand,advance:impl FnOnce(&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{if cx.original_source_turn_identity().is_some(){semio_framework_job::close_original_source_effect_step(cx,demand,advance)}else{semio_framework_job::close_original_effect_step(cx,demand,advance)}}\n"+anchor)
f=root/S;s=f.read_text()
doc="/// 🎫️ Closes a typed receiver under the turn's own Source, which its schema matcher requires to return its binding.\n"
if doc not in s:f.write_text(s.replace('pub fn retired_receiving_poll(',doc+'pub fn retired_receiving_poll(',1))
for path in ['⚛️reactor/🏃️runtime/🎞️command/📥️custody/🛂️manifest/metadata.rs']:
    sub(path,'retired_poll(cx,d,|effect|receiver_close(receiver,body,effect))','retired_receiving_poll(cx,d,|effect|receiver_close(receiver,body,effect))')
sub('⚛️reactor/🏃️runtime/🎞️command/📥️custody/🛂️manifest/metadata.rs','receiving_primary,retired,retired_poll};','receiving_primary,retired,retired_poll,retired_receiving_poll};')
