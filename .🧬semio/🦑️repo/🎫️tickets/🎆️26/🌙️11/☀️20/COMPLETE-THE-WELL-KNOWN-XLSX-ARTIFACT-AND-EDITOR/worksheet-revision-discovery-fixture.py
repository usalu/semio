from pathlib import Path
import shutil
import subprocess
t=Path(__file__).resolve().parent
g=t/"🗑️generated"
o=g/"rev-discovery"
session=g/"rev-session"
for name in ("source.rs","future-birth.rs","session.rs","revision.rs","revision-session-source.rs"):
    (o/name).write_bytes((session/name).read_bytes())
s=(session/"fixture.rs").read_text().split("use session::{ReservedWorksheetRevisionSession as Session")[0]
s=s.replace("#[derive(Clone, Copy, Default)]\nstruct RetainedCloneProgress", "#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]\nstruct RetainedCloneProgress")
s=s.replace("impl StepContext<'_> {","""impl StepContext<'_> {
    fn retained_progress(&self) -> RetainedCloneProgress { RetainedCloneProgress { copied_bytes: self.copied, ..Default::default() } }
    fn with_original_retirement<R>(&mut self, f: impl FnOnce(&mut Self) -> Result<R, ValueError>) -> Result<R, ValueError> {
        let retiring = std::mem::replace(&mut self.retiring, true);
        let result = f(self);
        self.retiring = retiring;
        result
    }""",1)
s=s.replace("pub struct WorksheetAddressCursor { completed: bool }", "pub struct WorksheetAddressCursor { completed: bool, count: u8 }")
s=s.replace("impl WorksheetAddressCursor {", "impl WorksheetAddressCursor {\n    fn retained_revision_count(&self) -> u8 { self.count }",1)
s=s.replace('Poll::Ready(if turn.cancel { Err("cancelled") } else { Ok(()) })', 'Poll::Ready(if turn.cancel { Err("cancelled") } else { self.count += 1; Ok(()) })')
s=s.replace("RetirementDemand { copy_bytes: 1, ..Default::default() }", "RetirementDemand { copy_bytes: 1, depth: 1, ..Default::default() }")
s+="\n"+(t/"worksheet-revision-discovery-model.inc").read_text()
d=(o/"discovery.rs").read_text()
a=d.index("    pub fn acknowledge_revision_result_borrowed(")
z=d.index("    pub(crate) fn address_ready",a)
s+="\nimpl WorksheetDiscoveryWork {\n"+d[a:z]+"}\n"
s+='\ninclude!("lane.rs");\n'
s+="\n"+(t/"worksheet-revision-discovery-tests.inc").read_text().replace("unwrap().copy_bytes != 0","unwrap().depth != 0")
f=o/"fixture.rs"
f.write_text(s)
rustc=shutil.which("rustc") or str(Path.home()/".cargo/bin/rustc")
subprocess.run([rustc,"--edition=2024","--test",str(f),"-o",str(o/"fixture")],check=True)
subprocess.run([str(o/"fixture")],check=True)
