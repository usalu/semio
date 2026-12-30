from pathlib import Path
import subprocess
source=Path("🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/⚠️diagnostic/🦀️.rs").read_text()
i=source.index("pub enum RetainedDiagnosticPart");j=source.index("/// 🏷️ Diagnostic addresses",i)
declarations=source[i:j]
i=source.index(" fn validate_spec(");j=source.index("\n /// 📏️",i)
validate=source[i:j]
code='''#![allow(dead_code)]
#[derive(Clone,Copy)] enum Severity { Info }
#[derive(Clone,Copy)] enum ValueRefusalKind { OwnershipLimit, InvariantViolated }
#[derive(Debug)] struct ValueError;
impl ValueError { fn invariant(_: &str)->Self{Self} fn literal(_:ValueRefusalKind,_:&str)->Self{Self} }
const MUTATION_MESSAGE_ENTRY_BYTES:usize=4096;
'''+"\n#[derive(Clone,Copy)]\n"+declarations+'''
#[derive(Default)] struct Prep<const N:usize> { spec:Option<RetainedDiagnosticSpec>, closing:bool }
impl<const N:usize> Prep<N> {
'''+validate+'''
}
fn main(){
 use RetainedDiagnosticPart::*;
 let counted=RetainedDiagnosticSpec::with_parts(Severity::Info,"mutation.cascade",&[Detail(0),Text(" affected")]);
 let joined=RetainedDiagnosticSpec::with_parts(Severity::Info,"mutation.cascade",&[ListJoined]);
 assert!(Prep::<1>::default().validate_spec(counted,true).is_ok());
 assert!(Prep::<0>::default().validate_spec(joined,false).is_err());
 println!("Listed targets and missing lists validated");
}
'''
out=Path(__file__).parent/"🗑️generated/puzzle";out.mkdir(parents=True,exist_ok=True)
s=out/"diagnostic.rs";b=out/"diagnostic-check";s.write_text(code)
subprocess.run(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc","--edition=2021",str(s),"-o",str(b)],check=True)
subprocess.run([str(b.resolve())],check=True)
