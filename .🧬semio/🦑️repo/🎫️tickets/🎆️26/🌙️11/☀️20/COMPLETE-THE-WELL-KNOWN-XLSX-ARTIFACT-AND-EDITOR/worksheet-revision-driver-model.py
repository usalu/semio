from pathlib import Path
import shutil
import subprocess

t=Path(__file__).resolve().parent
g=t/"🗑️generated"
o=g/"rev-driver"
p=g/"rev-future"
for n in ("future-birth.rs","source.rs"):
    (o/n).write_bytes((p/n).read_bytes())
s=(p/"fixture.rs").read_text().split("use future_birth::WorksheetFutureBirth;")[0]
s=s.replace("struct Effect(bool, Option<usize>);", """struct Grant { maximum_copy_bytes: usize }
struct Effect(bool, Option<usize>, usize, u64, u64);
type RetainedAllocationEffect<'a> = Effect;""")
s=s.replace("fn performed(&mut self, work: u64) -> Result<bool, ValueError> { Ok(work == 1 && self.0) }",
    """fn performed(&mut self, work: u64) -> Result<bool, ValueError> {
        if !self.0 || work > self.3 - self.4 { return Ok(false); }
        self.4 += work;
        Ok(true)
    }
    fn remaining_work_units(&self) -> Result<u64, ValueError> { Ok(self.3 - self.4) }
    fn grant(&self) -> Grant { Grant { maximum_copy_bytes: self.2 } }""")
s=s.replace("Ok(Some((f((), &mut Effect(self.effect, None)), u128::from(self.effect))))", """let mut effect = Effect(self.effect, None, self.budget, self.fuel, 0);
        let result = f((), &mut effect);
        Ok(Some((result, u128::from(effect.4))))""")
s=s.replace("pub struct ValueError;", "pub struct ValueError;")
s=s.replace("fn invariant(_: &str) -> Self { Self }", "fn invariant(_: &str) -> Self { Self } fn with_retained_progress(self, _: RetainedCloneProgress) -> Self { self }",1)
s=s.replace("pub struct RevisionPollTurn { funded: bool }", """pub struct RevisionPollTurn {
    funded: bool, cancel: bool, work_limit: usize, work: usize, copied: usize, reserved: usize,
    released: usize, copy_bytes: usize, capacity_bytes: usize, release_bytes: usize,
    copy_required: usize, capacity_required: usize, release_required: usize,
    return_copy_bytes: usize, page_allocation: Option<usize>,
}""")
s=s.replace("impl WorksheetAddressCursor {", """impl WorksheetAddressCursor {
    fn retained_revision_pending(&self, _: &Arc<XlsxSnapshot>) -> Result<bool, &'static str> { Ok(!self.completed) }
""")
a=s.index("            if !current(&source)")
z=s.index("        }).await;",a)
s=s[:a]+"""            if !current(&source) || fixed != std::ptr::from_ref(project(&source)) as usize {
                return Poll::Ready(Err("source changed"));
            }
            assert!(turn.work_limit != 0);
            turn.work = 1;
            if self.completed {
                turn.return_copy_bytes = 0;
                Poll::Ready(if turn.cancel { Err("cancelled") } else { Ok(()) })
            } else {
                self.completed = true;
                turn.return_copy_bytes = 1;
                Poll::Pending
            }
"""+s[z:]
a=s.index("\nmod revision {")+1
z=s.index('#[path = "future-birth.rs"]',a)
s=s[:a]+'#[path = "revision.rs"]\nmod revision;\n'+s[z:]
s+="\n"+(t/"worksheet-revision-driver-tests.inc").read_text()
f=o/"fixture.rs"
f.write_text(s)
rustc=shutil.which("rustc") or str(Path.home()/".cargo/bin/rustc")
subprocess.run([rustc,"--edition=2024","--test",str(f),"-o",str(o/"fixture")],check=True)
subprocess.run([str(o/"fixture")],check=True)
