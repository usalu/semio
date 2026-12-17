from pathlib import Path
import subprocess
p=Path(__file__).parent
source=Path("🌎️hub/🗿️artifact-authority/🦀️.rs").read_text()
patch=(p/"hub-trusted-root-visitor.DRAFT.patch").read_text().splitlines()
adds="\n".join(x[1:] for x in patch if x.startswith("+") and not x.startswith("+++"))
start=adds.index("/// 🪪️ One codec-derived")
trait=source[source.index("/// 🧪️ Trusted codec port;"):source.index("/// 📜️ Check In")]
method=adds[adds.index("    /// 🗺️ Visits every external root"):]
method=method[:method.index("    }\n")+6]+"\n"
trait=trait.replace("    /// ➡️ Applies exactly one",method+"    /// ➡️ Applies exactly one",1)
definitions=adds[start:adds.index("    /// 🗺️ Visits every external root")]
text=definitions+trait+(p/"hub-codec-root-visitor-test.rs").read_text()
rustc=subprocess.check_output(["rustup","which","--toolchain","nightly-2026-07-20","rustc"],text=True).strip()
out=p/"🗑️generated/hub-codec-root-visitor-test"
status=subprocess.run([rustc,"--edition=2021","--test","-Awarnings","-o",str(out),"-"],input=text,text=True).returncode
if status:raise SystemExit(status)
subprocess.run([str(out.resolve())],check=True)
