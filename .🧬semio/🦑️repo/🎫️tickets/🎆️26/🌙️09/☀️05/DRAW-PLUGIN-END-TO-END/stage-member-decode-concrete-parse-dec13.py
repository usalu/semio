"""🧪 Stage a concrete JSON parser turn outside the typed receiving monomorphization."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZIP_DEFLATED
import json

p=Path(__file__).parent
g=p/"🗑️generated"
capture=g/"wgpu-mounted-canvas-retained-scene-clip-candidate-dec13-member-decode-1810-dependencies-peer.zip"
path="🧰️framework/🔨️modules/🎒️pack/🔤️json/📥️decode/🧳️receiving/🦀️.rs"
expected="3668f1f59da8dbd61c49ab51c75de8d899b371c2410f89ddce6c5d90e16569bf"
with ZipFile(capture) as z:
    meta=json.loads(z.read("manifest.json"))
    assert meta["effective"][path]["sha256"]==expected
    raw=z.read("peer/"+expected)
assert sha256(raw).hexdigest()==expected
s=raw.decode()
start=s.index(" fn local(")
end=s.index(" fn advance_turn(",start)
local=s[start:end].replace(" fn local(","fn local(",1)
s=s[:start]+s[end:]
s=s.replace("Self::local(","local(")
start=s.index("   Phase::Parse=>{",s.index(" fn advance_turn("))
end=s.index("   Phase::Source=>",start)
old=s[start:end]
begin=old.index("    let poll=local(")
finish=old.index("    if matches!(&poll",begin)
body=old[begin:finish].replace("&mut self.action,&mut self.local_authority","action,authority",1)
helper="""#[inline(never)]
fn parse_turn(wire:&ManuallyDrop<Option<RetainedOwnedProjection<Vec<u8>>>>,parser:&mut ManuallyDrop<Option<JsonGrammarCursor<DslValue>>>,source_admission:&mut ManuallyDrop<Option<RetainedCloneSourceAdmission<DslValue,DslValue>>>,error:&mut ManuallyDrop<Option<JsonError>>,faulted:&mut bool,action:&mut NativeReceivingChild<ValueError>,authority:&mut Option<NativeLocalAuthority<ValueError>>,control:&mut NativeDecodeControl<'_>,d:RetirementDemand,g:RetainedCloneGrant,q:u64,maximum_work_units:u64,header_length:usize)->Result<RetainedWorkPoll<RetainedCloneStep,NativeReceivingFailure>,ValueError>{
 use RetainedWorkPoll::Complete;
"""+body+""" Ok(poll)
}
"""
replacement="""   Phase::Parse=>{
    let poll=parse_turn(&self.wire,&mut self.parser,&mut self.source_admission,&mut self.error,&mut self.faulted,&mut self.action,&mut self.local_authority,control,d,g,q,maximum_work_units,header_length)?;
    if matches!(&poll,Complete(turn) if turn.result.is_ok())&&self.source_admission.is_some(){self.phase=Phase::Source}
    poll
   },
"""
s=s[:start]+replacement+s[end:]
i=s.index("impl<M:NativeReceive<DslValue>+Sync> OriginalJsonReceiving<M>{")
s=s[:i]+local+helper+s[i:]
out=g/"member-decode-concrete-parse-dec13.zip"
with ZipFile(out,"x",ZIP_DEFLATED) as z:
    z.writestr("tree/"+path,s)
    z.writestr("stage.json",json.dumps({"bases":{path:expected},"outputs":{path:sha256(s.encode()).hexdigest()}},ensure_ascii=False))
print(json.dumps({"stage":str(out),"base":expected,"output":sha256(s.encode()).hexdigest(),"archive":sha256(out.read_bytes()).hexdigest()}))

