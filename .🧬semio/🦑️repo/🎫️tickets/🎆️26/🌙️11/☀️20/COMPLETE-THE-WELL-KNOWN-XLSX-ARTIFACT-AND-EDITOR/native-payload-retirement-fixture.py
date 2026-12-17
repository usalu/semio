from pathlib import Path
import shutil
import subprocess

root=Path(__file__).parent
out=root/"🗑️generated"/"ingress-payload-close"
s=(root/"native-argument-retirement-fixture.inc").read_text()
s=s.replace("""   let crate::close_producer::ClipboardCloseTarget::Arguments(source)=&mut c.target;
   source.turns+=1;""", """   match &mut c.target{
    crate::close_producer::ClipboardCloseTarget::Arguments(source)=>source.turns+=1,
    crate::close_producer::ClipboardCloseTarget::Native(packet)=>packet.turns+=1,
    crate::close_producer::ClipboardCloseTarget::Text(_)=>unreachable!(),
   }""")
s=s.replace(""" pub enum ClipboardCloseTarget<'a>{ Arguments(&'a mut crate::action_source::OwnedArgumentSource) }""", """ #[derive(Default)]
 pub struct Packet{pub turns:u8,pub held:bool}
 impl Packet{pub fn close_quote(&self, _:usize)->Result<Option<(RetirementDemand,u64,usize)>,ValueError>{
  Ok((!self.held).then_some((RetirementDemand,2,2)))
 }}
 pub enum ClipboardCloseTarget<'a>{ Arguments(&'a mut crate::action_source::OwnedArgumentSource),Native(&'a mut Packet),Text(()) }""")
s=s.replace("""   let ClipboardCloseTarget::Arguments(a)=&c.target;
   Ok(Self{ptr:std::ptr::from_ref(&**a) as usize,body:c.body,turn:c.turn})""", """   let ptr=match &c.target{
    ClipboardCloseTarget::Arguments(a)=>std::ptr::from_ref(&**a) as usize,
    ClipboardCloseTarget::Native(a)=>std::ptr::from_ref(&**a) as usize,
    ClipboardCloseTarget::Text(_)=>unreachable!(),
   };
   Ok(Self{ptr,body:c.body,turn:c.turn})""")
s=s.replace('#[path="argument-retirement.rs"] mod argument_retirement;', '#[path="payload-retirement.rs"] mod argument_retirement;\nuse close_producer::ClipboardCloseTarget as Target;')
s=s.replace('argument_retirement::ArgumentRetirement','argument_retirement::PayloadRetirement')
s=s.replace('::select(&mut original,16,5).unwrap()','::select(Target::Arguments(&mut original),16,5).unwrap().unwrap()')
s=s.replace('receive(&mut original,','receive(Target::Arguments(&mut original),')
s=s.replace('receive(&mut foreign,','receive(Target::Arguments(&mut foreign),')
s=s.replace('pub struct RetainedCloneGrant(u8);','pub struct RetainedCloneGrant{ maximum_items:usize }')
for value in range(3):
 s=s.replace(f'RetainedCloneGrant({value})',f'RetainedCloneGrant{{maximum_items:{value}}}')
s+="""
#[test]
fn the_packet_quote_is_frozen_and_its_two_item_grant_is_checked() {
 let mut retirement=argument_retirement::PayloadRetirement::default();
 let mut packet=close_producer::Packet{turns:0,held:true};
 assert!(argument_retirement::PayloadRetirement::select(Target::Native(&mut packet),16,5).unwrap().is_none());
 packet.held=false;
 argument_retirement::PayloadRetirement::select(Target::Native(&mut packet),16,5).unwrap().unwrap()(&mut retirement);
 let mut native=native_decoding::Native{turn:5};
 let mut cx=StepContext{native:&mut native,offered:RetainedCloneGrant{maximum_items:1}};
 let mut out=None;
 assert!(retirement.receive(Target::Native(&mut packet),&mut out,&mut cx).is_err());
 assert_eq!(packet.turns,0);
 cx.offered.maximum_items=2;
 assert!(retirement.receive(Target::Native(&mut packet),&mut out,&mut cx).unwrap());
 assert_eq!(out.take(),Some(Ok(())));
 assert!(retirement.receive(Target::Native(&mut packet),&mut out,&mut cx).unwrap());
 assert!(out.take().unwrap().is_err());
 assert_eq!(packet.turns,2);
 retirement.retire();
 assert!(retirement.terminal_is_empty());
}
"""
fixture=out/"payload-retirement-test.rs"
fixture.write_text(s)
rustc=shutil.which("rustc") or str(Path.home()/".cargo/bin/rustc")
binary=out/"payload-retirement-test"
subprocess.run([rustc,"--edition=2024","--test",str(fixture),"-o",str(binary)],check=True)
subprocess.run([str(binary)],check=True)
