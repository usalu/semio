# Typecheck the actual scalar close against cached native value and XML crates.
from pathlib import Path
import tempfile,subprocess,shutil
root=Path("/Users/ueli/Documents/semio")
cache=root/".cache/b/r/m/u/l"
framework=list(cache.rglob("libsemio_framework_value-*.rmeta"))
xml=list(cache.rglob("libsemio_s_artifact_stdio_xml-*.rmeta"))
dirs={p.parent for p in cache.rglob("*.rmeta")}
src=root/"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations/🧳️retained-insert/♻️numeric-close.rs"
code=r"""
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneStep,RetirementDemand,ValueError};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
pub struct Input;
impl Input{pub fn close_demand(&self)->RetirementDemand{Default::default()}pub fn close(&mut self,_:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{Ok(RetainedCloneStep::Complete(Default::default()))}}
pub struct Row{pub input:Option<Input>,pub row:Option<XmlNode>}
pub struct Inputs{pub node:Option<XmlNode>}
pub struct ScalarNumericStage;
pub struct ScalarNumericStageReturn{pub node:Option<XmlNode>}
impl ScalarNumericStageReturn{pub fn close_non_node_demand(&self)->Result<Option<RetirementDemand>,ValueError>{Ok(None)}pub fn close_non_node(&mut self,_:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{Ok(RetainedCloneStep::Complete(Default::default()))}}
impl ScalarNumericStage{pub fn return_demand()->RetirementDemand{Default::default()}pub fn take_state(&mut self,_:&mut Option<ScalarNumericStageReturn>,_:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{Ok(RetainedCloneStep::Complete(Default::default()))}}
pub struct ScalarNumericDecisionReturn{pub stage:ScalarNumericStage,pub row:Option<Row>,pub inputs:Inputs}
impl ScalarNumericDecisionReturn{pub fn close_non_node_demand(&self)->Result<Option<RetirementDemand>,ValueError>{Ok(None)}pub fn close_non_node(&mut self,_:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{Ok(RetainedCloneStep::Complete(Default::default()))}}
#[path="PATH"]mod numeric_close;
""".replace("PATH",str(src))
with tempfile.TemporaryDirectory(prefix="numeric-native-type-",dir=Path(__file__).parent/"🗑️generated") as d:
 d=Path(d);source=d/"law.rs";source.write_text(code)
 errors=[]
 for f in framework:
  for x in xml:
   cmd=[shutil.which("rustc"),"--edition=2021","--crate-type=lib","--emit=metadata","-Awarnings",str(source),"-o",str(d/"law.rlib"),"--extern",f"semio_framework_value={f}","--extern",f"semio_s_artifact_stdio_xml={x}"]+[arg for q in dirs for arg in ("-L",f"dependency={q}")]
   p=subprocess.run(cmd,capture_output=True,text=True,timeout=45)
   if p.returncode==0:print("Actual framework and XML rlib typecheck passed",f.name,x.name);raise SystemExit(0)
   errors.append(p.stderr)
 best=next((e for e in errors if 'error[E0463]' not in e),errors[0]);print(best[-9000:]);raise SystemExit("No cached native rlib combination typechecked")
