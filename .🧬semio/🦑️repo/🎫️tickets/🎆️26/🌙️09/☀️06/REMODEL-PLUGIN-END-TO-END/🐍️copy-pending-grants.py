from pathlib import Path
import subprocess
r=Path.cwd();ticket=r/'.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END'
media=(r/'🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🗄️document-archive-load/🦀️.rs').read_text();a=media.index('pub struct ArchiveCopyRoot {');b=media.index('\n\n#[doc(hidden)]',a);root=media[a:b]
s=(r/'🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs').read_text();start=s.index('if active.state == ActiveDocumentArchiveLoadState::Pending',s.index('pub fn advance_document_archive_load('));end=s.index('        match active.phase',start);pending=s[start:end];assert 'copy_bytes: size_of::<ArchiveCopyRoot>()' in s[s.index('pub fn document_archive_load_demands'):start]
program=r"""
mod store{pub const MEMBER_OPEN_IDENTITY_BYTES:usize=256;}
ROOT
#[derive(Clone,Copy,PartialEq)] enum ArchiveLoadIntent{Copy,Restore}
#[derive(Clone,Copy,PartialEq)] enum ActiveDocumentArchiveLoadState{Pending,Running}
struct Active{intent:ArchiveLoadIntent,state:ActiveDocumentArchiveLoadState,copy_root:Option<ArchiveCopyRoot>}
#[derive(Clone,Copy,Default)] struct RetainedCloneProgress{copied_items:usize,copied_bytes:usize}
struct Grant{maximum_items:usize,maximum_copy_bytes:usize,maximum_depth:usize}
struct Cx{fuel:usize,yielding:bool,spent:usize}
impl Cx{fn should_yield(&self)->bool{self.yielding}fn fuel_remaining(&self)->usize{self.fuel}fn consume_retained(&mut self,p:RetainedCloneProgress)->Result<(),&'static str>{self.spent+=p.copied_bytes;Ok(())}fn consume_fuel(&mut self,n:usize){self.fuel-=n}}
struct Target{id:String} struct Store{target:Target} impl Store{fn envelope(&self)->&Target{&self.target}fn generation_now(&self)->u64{7}}
struct Stores{store:Store} struct Child{document_incarnation:u64}
enum PluginLifecycleStep{Progress(RetainedCloneProgress)}
fn run(active:&mut Active,stores:&Stores,child_composition:&Child,grant:Grant,cx:&mut Cx)->Result<PluginLifecycleStep,&'static str>{let empty=RetainedCloneProgress::default();let item=RetainedCloneProgress{copied_items:1,..empty};let missing=|s|s;PENDING unreachable!()}
fn main(){let stores=Stores{store:Store{target:Target{id:String::from("target")}}};let child=Child{document_incarnation:2};let need=std::mem::size_of::<ArchiveCopyRoot>();for kind in 0..5{let mut a=Active{intent:ArchiveLoadIntent::Copy,state:ActiveDocumentArchiveLoadState::Pending,copy_root:None};let mut c=Cx{fuel:if kind==3{0}else{1},yielding:kind==4,spent:0};let g=Grant{maximum_items:if kind==0{0}else{1},maximum_copy_bytes:if kind==1{need-1}else{need},maximum_depth:if kind==2{0}else{1}};run(&mut a,&stores,&child,g,&mut c).unwrap();assert!(a.state==ActiveDocumentArchiveLoadState::Pending&&a.copy_root.is_none()&&c.spent==0);}let mut a=Active{intent:ArchiveLoadIntent::Copy,state:ActiveDocumentArchiveLoadState::Pending,copy_root:None};let mut c=Cx{fuel:1,yielding:false,spent:0};run(&mut a,&stores,&child,Grant{maximum_items:1,maximum_copy_bytes:need,maximum_depth:1},&mut c).unwrap();assert!(a.state==ActiveDocumentArchiveLoadState::Running&&a.copy_root.unwrap().matches_destination("target",7,2)&&c.spent==need&&c.fuel==0);}
""".replace('ROOT',root).replace('PENDING',pending)
out=ticket/'🗑️generated/28/copy-pending-grants';out.mkdir(parents=True,exist_ok=True);rustc=Path.home()/'.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc';subprocess.run([str(rustc),'--edition=2021','-Awarnings','-','-o',str(out/'check')],input=program,text=True,check=True,timeout=12);subprocess.run([str(out/'check')],check=True,timeout=5);print('actual Pending branch denies five unfunded/yielded grants and advances exactly once when funded')
