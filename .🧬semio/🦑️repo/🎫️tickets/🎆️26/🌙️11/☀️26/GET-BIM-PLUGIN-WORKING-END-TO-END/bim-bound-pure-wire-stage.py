from pathlib import Path
from hashlib import sha256
from difflib import unified_diff
import runpy
root=Path(__file__).resolve().parents[7]
here=Path(__file__).parent
scope=runpy.run_path(str(here/'bim-pure-wire-stage.py'))
assert sha256((here/'bim-pure-wire.patch').read_bytes()).hexdigest()=='b8fc5b82fb2f20d7c6017a4bc5b4372c4c31e6c2479e0a5ef3959b9ed796ef76'
projected={str(p):b for p,a,b in scope['parts']}
parts={}
def get(path):
 path=str(path)
 if path not in parts:
  old=projected.get(path)
  if old is None: old=(root/path).read_text()
  parts[path]=[old,old]
 return parts[path][1]
def put(path,text): parts[str(path)][1]=text
def replace(text,old,new):
 assert text.count(old)==1,(old,text.count(old))
 return text.replace(old,new)
base=Path('🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr')
owner=base/'🧵️channel/🧩️command-decode/🧾️command-owner/🦀️.rs'
s=get(owner)
s=replace(s,'pub use pure_wire::OriginalPureWireLease;','''pub use pure_wire::OriginalPureWireLease;
#[path="🔗️bound-pure-wire/🦀️.rs"]
mod bound_pure_wire;
pub use bound_pure_wire::{BoundOriginalPureWire, OriginalPureWirePreclaim};''')
s=replace(s,'pub struct DecodedAppCommandOwner {','pub struct DecodedAppCommandOwner {\n    pure_wire_identity: Option<u64>,')
s=replace(s,'    pub(in super::super) command: Option<AppCommand>,','    command: Option<AppCommand>,')
s=replace(s,'Self { command: Some(command), close_stage: 0,','Self { pure_wire_identity: None, command: Some(command), close_stage: 0,')
s=replace(s,'pub fn original_command_mut(&mut self) -> Option<&mut AppCommand> { self.command.as_mut() }','pub fn original_command_mut(&mut self) -> Option<&mut AppCommand> { if self.pure_wire_identity.is_some() { None } else { self.command.as_mut() } }')
s=replace(s,'''        self.command.take()
    }

    pub fn close_step''','''        if self.pure_wire_identity.is_some() { None } else { self.command.take() }
    }

    pub fn close_step''')
s=replace(s,'let grant=cx.retained_grant();if cx.retirement_should_yield(){return Ok(false)}','let grant=cx.retained_grant();if cx.retirement_should_yield()||self.pure_wire_identity.is_some(){return Ok(false)}')
s=replace(s,'        if self.archive_parent_pages.is_some() || self.archive_parent_close.is_some() { return (false,0,0) }','        if self.pure_wire_identity.is_some() || self.archive_parent_pages.is_some() || self.archive_parent_close.is_some() { return (false,0,0) }')
s=replace(s,'self.command.is_none()&&self.original_close.is_none()','self.pure_wire_identity.is_none()&&self.command.is_none()&&self.original_close.is_none()')
put(owner,s)
channel=base/'🧵️channel/🦀️.rs';s=get(channel);s=replace(s,'DecodedAppCommandOwner, OriginalPureWireLease, PagedAppCommandDecodeCursor','BoundOriginalPureWire, DecodedAppCommandOwner, OriginalPureWireLease, OriginalPureWirePreclaim, PagedAppCommandDecodeCursor');put(channel,s)
spr=base/'🦀️.rs';s=get(spr);s=replace(s,'ChildPackEntry, DecodedAppCommandOwner, OriginalPureWireLease,','ChildPackEntry, BoundOriginalPureWire, DecodedAppCommandOwner, OriginalPureWireLease, OriginalPureWirePreclaim,');put(spr,s)
ingress=Path('🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🧰️ops/📥️ingress/🦀️.rs')
assert sha256((root/ingress).read_bytes()).hexdigest()=='bf6f78160172e278b661e86028d65f3aee3cee550f0e40626ad70177cf3831d0'
s=get(ingress)
s=replace(s,'pub struct OriginalCommandExchangeState{','''pub struct OriginalCommandExchangeState{
 pub pure_wire:Option<protocol::BoundOriginalPureWire>,
 pub pure_wire_preclaim:Option<protocol::OriginalPureWirePreclaim>,
 pub pure_wire_closing:bool,''')
s=replace(s,'impl OriginalCommandExchangeState{','''impl OriginalCommandExchangeState{
 pub fn admit_decoded_pure_wire(&mut self,owner:&mut protocol::DecodedAppCommandOwner,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
  if self.pure_wire_closing{return Err(ValueError::invariant("pure wire admission is closing").into())}
  if self.pure_wire_preclaim.is_none(){owner.reserve_original_pure_wire(&mut self.pure_wire_preclaim,cx)?;return Ok(false)}
  owner.admit_original_pure_wire(self.pure_wire_preclaim.as_mut().expect("pure wire preclaim"),&mut self.pure_wire,cx)
 }
 /// ♻️ Returns the native receiving continuation before enclosing exchange retirement.
 pub fn retire_pure_wire_admission(&mut self,owner:&mut protocol::DecodedAppCommandOwner,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
  if let Some(claim)=self.pure_wire_preclaim.as_ref(){claim.validate_retirement(owner,cx)?;}
  if !self.pure_wire_closing{
   let p=RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<bool>(),..Default::default()};
   if cx.retirement_should_yield()||cx.fuel_remaining()==0||cx.retained_grant().maximum_depth==0||!p.fits(cx.retained_grant()){return Ok(false)}
   cx.consume_retained(p)?;cx.consume_fuel(1);self.pure_wire_closing=true;return Ok(false)
  }
  match self.pure_wire_preclaim.as_mut(){Some(claim)=>claim.retire_step(owner,cx),None=>Ok(true)}
 }''')
s=replace(s,'pub const fn empty()->Self{Self{frames:Vec::new(),','pub fn empty()->Self{Self{pure_wire:None,pure_wire_preclaim:None,pure_wire_closing:false,frames:Vec::new(),')
s+='\n#[cfg(test)]\n#[path="🧪️tests/🧷️pure-wire/🦀️.rs"]\nmod pure_wire_handoff_tests;\n'
put(ingress,s)
for path,src in [(base/'🧵️channel/🧩️command-decode/🧾️command-owner/🔗️bound-pure-wire/🦀️.rs','bim-bound-pure-wire.rs'),(ingress.parent/'🧪️tests/🧷️pure-wire/🦀️.rs','bim-bound-pure-wire-fixture.rs'),(ingress.parent/'🧪️tests/🧷️pure-wire/🧫️.json','bim-bound-pure-wire.vectors.json'),(ingress.parent/'🧪️tests/🧷️pure-wire/🧫️.schema.json','bim-bound-pure-wire.schema.json')]:
 assert not (root/path).exists(),str(path)
 parts[str(path)]=['',(here/src).read_text()]
out=here/'bim-bound-pure-wire.patch'
out.write_text(''.join(''.join(unified_diff(a.splitlines(True),b.splitlines(True),fromfile='a/'+path if a else '/dev/null',tofile='b/'+path)) for path,(a,b) in parts.items()))
pins=['# Bound pure wire source pins','']+[f'- {path}: {sha256(a.encode()).hexdigest() if a else "absent"} -> {sha256(b.encode()).hexdigest()}' for path,(a,b) in parts.items()]
(here/'bim-bound-pure-wire-pins.md').write_text('\n'.join(pins)+'\n')
print(sha256(out.read_bytes()).hexdigest())
