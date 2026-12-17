from pathlib import Path
import shutil
import subprocess
t=Path(__file__).resolve().parent
o=t/"🗑️generated"/"paste-ingress-owner"
s="".join((t/f"native-paste-ingress-owner-{name}.inc").read_text() for name in ("model","bootstrap"))
s=s.replace("#[derive(Default)] pub struct BootstrapOwner<A:ArtifactApp>","pub struct BootstrapOwner<A:ArtifactApp>")
needle="    impl<A:ArtifactApp> Unpin for BootstrapOwner<A>{}"
s=s.replace(needle,"    impl<A:ArtifactApp> Default for BootstrapOwner<A>{fn default()->Self{Self{phase:0,marker:std::marker::PhantomData}}}\n"+needle)
f=o/"fixture.rs"
f.write_text(s)
rustc=shutil.which("rustc") or str(Path.home()/".cargo/bin/rustc")
subprocess.run([rustc,"--edition=2024","--test",str(f),"-o",str(o/"fixture")],check=True)
subprocess.run([str(o/"fixture")],check=True)
