from pathlib import Path
import subprocess
source=Path("✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🦀️.rs").read_text()
out=Path(__file__).parent/"🗑️generated/puzzle"
out.mkdir(parents=True,exist_ok=True)
def extract(name):
 i=source.index("pub const fn "+name+"(");j=source.index("\n}",i)+2
 return source[i:j]
code="\n".join(extract(name) for name in ("default_preview_cam_pos","default_preview_cam_target","default_preview_fov"))+'''
const POSITION:[f64;3]=default_preview_cam_pos();
const TARGET:[f64;3]=default_preview_cam_target();
const FOV:f64=default_preview_fov();
fn main(){assert_eq!(POSITION,[4.0,-4.0,3.0]);assert_eq!(TARGET,[0.0,0.0,0.0]);assert_eq!(FOV,45.0);}
'''
path=out/"procedural-defaults.rs";binary=out/"procedural-defaults-test";path.write_text(code)
subprocess.run(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc","--edition=2021",str(path),"-o",str(binary)],check=True)
subprocess.run([str(binary.resolve())],check=True)
print("Production procedural camera defaults compile in constants and retain their values")
