"""🧪 Verify shared-string replacement inverse reaches the authenticated revision."""
from pathlib import Path
import tempfile,subprocess
from xml.dom import minidom
ticket=Path(__file__).parent
fixture=ticket/"audit-xlsx-replacement-revision-drive.py"
scope={"__file__":str(fixture),"__name__":"replacement_shared_refusal"}
exec(compile(fixture.read_text().split("\nwith tempfile.TemporaryDirectory",1)[0],str(fixture),"exec"),scope)
support=scope["support"]+"\nthread_local!{static SHARED:Cell<bool>=Cell::new(false);}\n"
old=scope["scope"]["scope"]["node"]
encode=scope["scope"]["scope"]["encode"]
shared=minidom.parseString('<c xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" r="B1" t="s"><v>0</v></c>').documentElement
old_code=encode(old);shared_code=encode(shared)
law=scope["law"]
assert old_code in law
law=law.replace(old_code,"if SHARED.with(Cell::get){"+shared_code+"}else{"+old_code+"}")
needle="     let mut revision=revision_driver::ReplacementRevisionDrive::default();"
law=law.replace(needle,needle+"let mut refused=false;")
old="      revision.advance(selected,snapshot,source,binding,patch,4096,4096,&mut next).result.unwrap();"
new="      revision.advance(selected,snapshot,source,binding,patch,4096,4096,&mut next).result.unwrap();"
assert old in law;law=law.replace(old,new)
old="     if cut==50 {assert!(revision.proof().is_some());}"
new="     if cut==50 {assert!(revision.proof().is_some());}"
assert old in law;law=law.replace(old,new)
needle="fn main(){"
assert needle in law;law=law.replace(needle,"fn main(){SHARED.with(|v|v.set(true));run(true,false,false,false,None);SHARED.with(|v|v.set(false));",1)
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as d:
 p=Path(d)/"law.rs";p.write_text(support+"\n"+scope["mounts"]+"\n"+scope["scope"]["scope"]["scope"]["scope"]["checks"]+scope["scope"]["glue"]+law)
 subprocess.run(["rustc","--edition=2021","-Awarnings",str(p),"-o",str(p.with_suffix(""))],check=True,timeout=30)
 subprocess.run([p.with_suffix("")],check=True,timeout=30)
print("Actual revision scheduler accepts shared-string authored replacement after its shaped revision completes")
