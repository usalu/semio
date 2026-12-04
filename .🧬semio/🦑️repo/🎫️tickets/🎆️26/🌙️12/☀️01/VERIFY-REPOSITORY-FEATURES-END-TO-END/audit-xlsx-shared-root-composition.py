"""🧪 Exercise actual shared revision scheduling with shaped native children."""
from pathlib import Path
import tempfile,subprocess
ticket=Path(__file__).parent
fixture=ticket/"audit-xlsx-replacement-revision-drive.py"
context={"__file__":str(fixture),"__name__":"shared_drive_fixture"}
exec(compile(fixture.read_text().split("root=scope[",1)[0],str(fixture),"exec"),context)
scope=context["scope"];support=context["support"]
root=scope["root"].with_name("shared-revision.rs")
mounts=scope["mounts"]+f"\n#[path=\"{root.resolve()}\"] mod shared_revision;\npub use shared_revision::SharedCellRevisionDrive;"
needle="     let before=used;RECOVER.with(|v|v.set(true));ACTION.with(|v|v.set(72));"
extra=r'''
     for cut in [0,1,2,3,4,50] {
      let mut revision=shared_revision::SharedCellRevisionDrive::default();
      let original=ReplacementCellSources{worksheet:views.worksheet,before:views.before,after:views.before,path:views.path};
      for turn in 1..100 {
       if revision.proof().is_some()||turn>cut{break;}
       let(d,w)=revision.quote(4096,4096).unwrap();let before=used;
       revision.advance(snapshot,original,4096,4096,&mut issued(&mut used,&mut actual,d,w-1)).result.unwrap();assert_eq!(used,before);
       if turn>1{let mut alien=issued(&mut used,&mut actual,d,w);alien.source=Some(Turn(8));assert!(revision.advance(snapshot,original,4096,4096,&mut alien).result.is_err());}
       let mut next=issued(&mut used,&mut actual,d,w);next.source=Some(Turn(17));revision.advance(snapshot,original,4096,4096,&mut next).result.unwrap();
      }
      if cut==50{assert!(revision.proof().is_some());}
      let mut close=issued(&mut used,&mut actual,RetirementDemand{copy_bytes:4096,depth:10,capacity_bytes:4096,release_bytes:4096,..Default::default()},1);close.source=Some(Turn(17));revision.begin_close(&mut close).result.unwrap();
      for _ in 0..100 {if revision.terminal_is_empty(){break}let(d,w)=revision.close_quote().unwrap();let mut close=issued(&mut used,&mut actual,d,w);close.source=Some(Turn(17));revision.close(&mut close).result.unwrap();}
      assert!(revision.terminal_is_empty());
     }
'''
glue=scope["glue"].replace("struct ReplacementCellRevision;\n","").replace("struct ReplacementCellSources<'a,'b,'c>{worksheet:Ref<'a,XmlNode>,before:Ref<'b,XmlNode>,after:Ref<'c,XmlNode>,path:[usize;3]}\n","")
glue="thread_local!{static SHARED_DONE:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}\n"+glue
glue=glue.replace('else {StoreCellSourceStatus::Accepted}', 'else if SHARED_DONE.with(|v|v.get()){StoreCellSourceStatus::Accepted}else{StoreCellSourceStatus::UnsupportedSharedString}')
glue=glue.replace('let result=pay(e,1).map(|()|Some(fixed_mark(Self::receive_demand())));','let result=pay(e,1).map(|()|{SHARED_DONE.with(|v|v.set(true));Some(fixed_mark(Self::receive_demand()))});')
old="fn project_shared_revision_sources<'a>(&self,_:Ref<'a,XlsxSnapshot>,_:Ref<'_,XlsxCellAddress>,_:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<(ReplacementCellSources<'a,'a,'a>,RetainedCloneProgress)>>{RetainedWorkOutcome{result:Err(ValueError(\"unexpected shared\")),work:0}}"
new="fn project_shared_revision_sources<'a>(&self,snapshot:Ref<'a,XlsxSnapshot>,_:Ref<'_,XlsxCellAddress>,e:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<(ReplacementCellSources<'a,'a,'a>,RetainedCloneProgress)>>{let before=e.performed_work();let result=(||{pay(e,1)?;let worksheet=snapshot.project(0,|s|&s.root);let cell=snapshot.project(0,|s|{let mut n=&s.root;for i in self.0.path{let XmlNode::Element{children,..}=n else{panic!()};n=&children[i];}n});Ok(Some((ReplacementCellSources{worksheet,before:cell,after:cell,path:self.0.path},fixed_mark(Self::receive_demand()))))})();RetainedWorkOutcome{result,work:e.performed_work()-before}}"
assert old in glue;glue=glue.replace(old,new)
assert needle in scope["law"];law=scope["law"].replace(needle,extra+needle).replace('fn run(authored:bool,unchanged:bool,rejected:bool,boolean:bool,cut:Option<usize>){','fn run(authored:bool,unchanged:bool,rejected:bool,boolean:bool,cut:Option<usize>){SHARED_DONE.with(|v|v.set(false));')
assert "SHARED_DONE.with(|v|v.get())" in glue
law=law.replace("if cut.is_none(){assert!(owner.decision_ready());", "if cut.is_none(){assert!(SHARED_DONE.with(|v|v.get()));assert!(owner.decision_ready());")
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as d:
 p=Path(d)/"law.rs";p.write_text(support+"\n"+mounts+"\n"+scope["scope"]["scope"]["scope"]["checks"]+glue+law)
 subprocess.run(["rustc","--edition=2021","-Awarnings",str(p),"-o",str(p.with_suffix(""))],check=True,timeout=120)
 subprocess.run([p.with_suffix("")],check=True,timeout=120)
print("Shared root decision drives provisional proof, promotion, cancellation and close with shaped source and native children")
