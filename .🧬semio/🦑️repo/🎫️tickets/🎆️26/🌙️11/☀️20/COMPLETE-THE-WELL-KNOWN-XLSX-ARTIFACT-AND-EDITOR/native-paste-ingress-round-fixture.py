from pathlib import Path
import shutil
import subprocess
t=Path(__file__).resolve().parent
g=t/"🗑️generated"
o=g/"paste-ingress-round"
s=(g/"paste-worksheet-work"/"fixture.rs").read_text().split("extern crate self as semio_s_artifact_stdio_xlsx_base_model;")[0]
s=s.replace("StepContext, InteractiveJobCloseStep, receive_original_retained_work","StepContext, receive_original_retained_work",1)
s=s.replace("#[derive(Clone, Copy, Default)]\npub struct RetirementDemand","#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]\npub struct RetirementDemand")
s=s.replace("fn original_source_turn_identity(&self) -> Option<u64> { Some(1) }",
    "fn original_source_turn_identity(&self) -> Option<u64> { Some(11) }\n    fn native_receiving_identity(&self) -> Option<(u8,u64)> { Some((3,7)) }")
for n in ("model","tests"): s+="\n"+(t/f"native-paste-ingress-round-{n}.inc").read_text()
f=o/"fixture.rs"
f.write_text(s)
rustc=shutil.which("rustc") or str(Path.home()/".cargo/bin/rustc")
subprocess.run([rustc,"--edition=2024","--test",str(f),"-o",str(o/"fixture")],check=True)
subprocess.run([str(o/"fixture")],check=True)
