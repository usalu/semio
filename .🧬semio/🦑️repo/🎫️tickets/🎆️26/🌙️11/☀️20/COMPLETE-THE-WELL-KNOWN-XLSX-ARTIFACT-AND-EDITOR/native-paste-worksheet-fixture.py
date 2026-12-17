from pathlib import Path
import shutil
import subprocess
t=Path(__file__).resolve().parent
g=t/"🗑️generated"
o=g/"paste-worksheet-work"
s=(g/"rev-driver"/"fixture.rs").read_text().split('#[path = "source.rs"]')[0]
s=s.replace("StepContext, receive_original_retained_work};", "StepContext, InteractiveJobCloseStep, receive_original_retained_work};",1)
s=s.replace("#[derive(Clone, Copy, Default)]\nstruct RetainedCloneProgress", "#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]\nstruct RetainedCloneProgress")
s=s.replace("enum RetainedCloneStep { Progress(RetainedCloneProgress), Complete(RetainedCloneProgress) }",
    """enum RetainedCloneStep { Progress(RetainedCloneProgress), Complete(RetainedCloneProgress) }
impl RetainedCloneStep { fn progress(&self) -> RetainedCloneProgress { match self { Self::Progress(p) | Self::Complete(p) => *p } } }""")
s=s.replace("    fn actual(", "    fn actual(")
a="    fn grant(&self) -> Grant { Grant { maximum_copy_bytes: self.2 } }"
assert s.count(a)==1
s=s.replace(a,a+"""
    fn performed_boundary(&self) -> u64 { self.4 }
    fn performed_since(&self, before: u64) -> Result<u128, ValueError> { Ok(u128::from(self.4-before)) }
    fn work_source_turn(&self) -> Option<u64> { Some(1) }
""")
a="impl StepContext<'_> {"
assert s.count(a)==1
s=s.replace(a,a+"\n    fn original_source_turn_identity(&self) -> Option<u64> { Some(1) }")
p=(g/"rev-driver"/"fixture.rs").read_text()
a=p.index("fn with_source")
b=p.index("#[test]",a)
s+="\n"+p[a:b]
s=s.replace("use std::{mem::size_of, sync::Arc};","use std::sync::Arc;",1)
s=s.replace("pub struct RetainedWorkOutcome { result: Result<RetainedCloneStep, ValueError>, work: u128 }",
    "pub struct RetainedWorkOutcome<T=RetainedCloneStep,E=ValueError> { result: Result<T,E>, work: u128 }")
s=s.replace("f: impl FnOnce((), &mut Effect) -> R","f: impl FnOnce(&Self, &mut Effect) -> R")
s=s.replace("f((), &mut effect)","f(self, &mut effect)")
s=s.replace("fn with_retained_progress(self", "fn retained_progress(&self) -> RetainedCloneProgress { Default::default() } fn with_retained_progress(self",1)
s+="""
extern crate self as semio_s_artifact_stdio_xlsx_base_model;
pub mod standards { pub mod v_ecma_376 { pub mod subsets { pub mod base { pub mod schema {
    pub mod snapshot { pub use crate::XlsxSnapshot; }
} } } } }
"""
for typename in ("RetainedCloneStep","RetainedCloneProgress","Grant"):
    import re
    s=re.sub(r"(?m)^(enum|struct) "+typename+r"\b",r"pub \1 "+typename,s,count=1)
for name in ("model","children","tests"):
    s+="\n"+(t/f"native-paste-worksheet-{name}.inc").read_text()
f=o/"fixture.rs"
f.write_text(s)
rustc=shutil.which("rustc") or str(Path.home()/".cargo/bin/rustc")
subprocess.run([rustc,"--edition=2024","--test",str(f),"-o",str(o/"fixture")],check=True)
subprocess.run([str(o/"fixture")],check=True)
