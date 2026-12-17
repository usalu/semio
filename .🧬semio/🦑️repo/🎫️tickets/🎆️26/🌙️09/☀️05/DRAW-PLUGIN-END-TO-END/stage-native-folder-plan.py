from pathlib import Path
import difflib
p=Path(__file__).parent;base=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document");plan=base/"🗺️archive-plan.rs";emitter=base/"🗺️archive-plan-emitter.rs"
def replace(s,a,b):
 assert s.count(a)==1,(a,s.count(a));return s.replace(a,b)
def plan_source():
 s=plan.read_text();anchor="use std::fmt::{self,Write};";s=replace(s,anchor,anchor+'\n/// 🪪️ Distinguishes browser numeric operations from native Folder operation strings.\npub(super) fn valid_archive_operation(operation:u64)->bool{(1..=9007199254740991).contains(&operation)||((1u64<<62)+1..1u64<<63).contains(&operation)}\nfn folder_operation(operation:u64)->bool{operation>(1u64<<62)&&operation<(1u64<<63)}')
 s=replace(s,'if operation==0||operation>9007199254740991||ordinal>=1024','if !valid_archive_operation(operation)||ordinal>=1024')
 s=replace(s,'let mut out=Self::empty();write!(&mut out,"{{\\"kind\\":\\"root\\",\\"operation\\":{operation},\\"ordinal\\":{ordinal},\\"root\\":\\"")','let mut out=Self::empty();let quote=if folder_operation(operation){"\\\\\\\""}else{""};write!(&mut out,"{{\\"kind\\":\\"root\\",\\"operation\\":{quote}{operation}{quote},\\"ordinal\\":{ordinal},\\"root\\":\\"")')
 s=replace(s,'if operation==0||operation>9007199254740991||roots>1024','if !valid_archive_operation(operation)||roots>1024')
 s=replace(s,'let mut out=Self::empty();write!(&mut out,"{{\\"kind\\":\\"complete\\",\\"operation\\":{operation},\\"roots\\":{roots}}}")','let mut out=Self::empty();let quote=if folder_operation(operation){"\\\\\\\""}else{""};write!(&mut out,"{{\\"kind\\":\\"complete\\",\\"operation\\":{quote}{operation}{quote},\\"roots\\":{roots}}}")')
 s=s.replace(chr(123)+chr(34)+chr(92)*3+chr(34)+chr(34)+chr(125),chr(123)+chr(34)+chr(92)+chr(34)+chr(34)+chr(125))
 return s
def emitter_source():
 s=emitter.read_text();s=replace(s,'if operation==0||operation>9007199254740991{return Err(ValueError::invariant("browser archive plan operation is outside its wire authority"))}','if !super::archive_plan::valid_archive_operation(operation){return Err(ValueError::invariant("archive plan operation is outside its wire authority"))}');s=replace(s,'pub fn new_snapshot(instance:u32,operation:u64,cx:&StepContext<\'_>)->Result<Self,ValueError>{let mut emitter=Self::new(instance,operation,cx)?;','pub fn new_snapshot(instance:u32,operation:u64,cx:&StepContext<\'_>)->Result<Self,ValueError>{if operation==0||operation>9007199254740991{return Err(ValueError::invariant("snapshot plan operation is outside its wire authority"))}let mut emitter=Self::new(instance,operation,cx)?;');return s
if __name__=="__main__":
 result=""
 for path,new in [(plan,plan_source()),(emitter,emitter_source())]:result+="".join(difflib.unified_diff(path.read_text().splitlines(True),new.splitlines(True),fromfile="a/"+str(path),tofile="b/"+str(path)))
 (p/"native-folder-plan.DRAFT.patch").write_text(result)
