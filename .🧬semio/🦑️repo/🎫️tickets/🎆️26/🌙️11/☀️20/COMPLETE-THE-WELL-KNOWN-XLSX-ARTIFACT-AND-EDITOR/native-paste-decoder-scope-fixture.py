from pathlib import Path
import shutil
import subprocess
t=Path(__file__).resolve().parent
g=t/"🗑️generated"
o=g/"paste-decoder-scope"
round=g/"paste-ingress-round"
(o/"round.rs").write_bytes((round/"round.rs").read_bytes())
(o/"api.rs").write_bytes((g/"typed-native-receiving"/"api.rs").read_bytes())
s=(round/"fixture.rs").read_text()
s=s.replace("struct Effect(", "pub struct Effect(",1)
s=s.replace("pub struct StepContext<'a> {","pub struct StepContext<'a> {\n    receiving: Receiving,",1)
s=s.replace("let mut cx = StepContext { binding:", "let mut cx = StepContext { receiving: Receiving, binding:",1)
for name in ("model","tests"):
    part=(t/f"native-paste-decoder-scope-{name}.inc").read_text()
    part=part.replace("impl<A:ArtifactApp+Unpin> BootstrapOwner<A>","impl<A:ArtifactApp> Unpin for BootstrapOwner<A> {}\n    impl<A:ArtifactApp> BootstrapOwner<A>")
    part=part.replace("assert!(matches!(receipt.call,Ok(Err(_)))));","assert!(matches!(receipt.call,Ok(Err(_))));")
    part=part.replace('    include!("api.rs");',(o/"api.rs").read_text())
    s+="\n"+part
f=o/"fixture.rs"
f.write_text(s)
rustc=shutil.which("rustc") or str(Path.home()/".cargo/bin/rustc")
subprocess.run([rustc,"--edition=2024","--test",str(f),"-o",str(o/"fixture")],check=True)
subprocess.run([str(o/"fixture")],check=True)
