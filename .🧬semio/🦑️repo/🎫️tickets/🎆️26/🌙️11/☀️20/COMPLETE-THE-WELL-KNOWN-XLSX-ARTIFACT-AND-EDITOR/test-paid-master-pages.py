from pathlib import Path
import subprocess,hashlib
t=Path(__file__).parent.resolve()
out=t/"🗑️generated/paid-master-pages"
out.mkdir(parents=True,exist_ok=True)
candidate=t/"paid-master-pages.rs"
code=candidate.read_text().split("\n",1)[1]
(out/"fixture.rs").write_text((t/"paid-master-pages-harness.rs").read_text().replace("__CANDIDATE__",code))
rustc=next((Path.home()/".rustup/toolchains").glob("nightly*"))/"bin"/"rustc"
subprocess.run([str(rustc),"--edition=2021",str(out/"fixture.rs"),"-o",str(out/"fixture")],check=True)
subprocess.run([str(out/"fixture")],check=True)
print("candidate sha256",hashlib.sha256(candidate.read_bytes()).hexdigest())
