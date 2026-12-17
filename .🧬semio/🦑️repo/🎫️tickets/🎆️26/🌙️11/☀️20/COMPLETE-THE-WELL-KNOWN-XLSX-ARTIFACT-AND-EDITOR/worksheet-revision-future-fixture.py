from pathlib import Path
import shutil
import subprocess

t=Path(__file__).resolve().parent
o=t/"🗑️generated"/"rev-future"
s=(t/"worksheet-revision-owner-fixture.rs").read_text()
s=s.replace('impl OriginalSourceBinding { fn matches', 'impl OriginalSourceBinding { fn borrow(cx: &StepContext<\'_>) -> Self { Self(cx.binding) } fn matches')
s=s.replace('impl ValueError { fn invariant', 'pub enum ValueRefusalKind { AllocationFailed }\nimpl ValueError { fn literal(_: ValueRefusalKind, _: &str) -> Self { Self } fn invariant')
for name in ("XlsxSnapshot","WorksheetReadView","RetirementDemand","RetainedWorkOutcome"):
    s=s.replace("struct "+name,"pub struct "+name,1)
s=s.replace('depth: usize }','depth: usize, capacity_bytes: usize, release_bytes: usize }',1)
s=s.replace('copied_bytes: usize }','copied_bytes: usize, retained_capacity_bytes: usize, released_bytes: usize }',1)
s=s.replace('struct Effect(bool);','struct Effect(bool, Option<usize>);')
s=s.replace('impl Effect { fn performed','impl Effect { fn actual(&mut self) -> &mut Option<usize> { &mut self.1 } fn performed')
s=s.replace('Effect(self.effect)','Effect(self.effect, None)')
s=s.replace('#[path = "🗑️generated/rev-owner/source.rs"]\nmod source;\nuse source::', '#[path = "source.rs"]\nmod reserved_revision_source;\nuse reserved_revision_source::')
for name in ("model","tests"):
    s+="\n"+(t/f"worksheet-revision-future-{name}.inc").read_text()
source=o/"fixture.rs"
source.write_text(s)
rustc=shutil.which("rustc") or str(Path.home()/".cargo/bin/rustc")
subprocess.run([rustc,"--edition=2024","--test",str(source),"-o",str(o/"fixture")],check=True)
subprocess.run([str(o/"fixture")],check=True)
