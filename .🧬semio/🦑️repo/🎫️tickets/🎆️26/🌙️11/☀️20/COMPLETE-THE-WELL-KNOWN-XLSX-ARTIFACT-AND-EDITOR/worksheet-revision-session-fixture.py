from pathlib import Path
import shutil
import subprocess
t=Path(__file__).resolve().parent
g=t/"🗑️generated"
o=g/"rev-session"
driver=g/"rev-driver"
(o/"future-birth.rs").write_bytes((driver/"future-birth.rs").read_bytes())
s=(driver/"fixture.rs").read_text().split("use future_birth::WorksheetFutureBirth;")[0]
a="impl<'a> WorksheetReadView<'a> {"
assert s.count(a)==1
s=s.replace(a,a+"""
    fn can_prepare(self, cx: &StepContext<'_>) -> bool { !cx.original_retirement_active() && self.matches_turn(cx) && self.retained_scratch_read().is_ok() }
    fn matches_turn(self, cx: &StepContext<'_>) -> bool { self.binding.matches(cx) }
""")
a="impl OriginalWorksheetRead {"
assert s.count(a)==1
s=s.replace(a,a+"""
    fn view(&self) -> WorksheetReadView<'_> { unreachable!("fixture executes reserved sessions only") }
""")
for name in ("model","tests"):
    s+="\n"+(t/f"worksheet-revision-session-{name}.inc").read_text()
f=o/"fixture.rs"
f.write_text(s)
rustc=shutil.which("rustc") or str(Path.home()/".cargo/bin/rustc")
subprocess.run([rustc,"--edition=2024","--test",str(f),"-o",str(o/"fixture")],check=True)
subprocess.run([str(o/"fixture")],check=True)
