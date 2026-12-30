"""🧪 Exercise actual Block3D snapshot and archive root tracer against the two-root gap."""
from pathlib import Path
from tempfile import TemporaryDirectory
import json,subprocess
root=Path.cwd();ticket=Path(__file__).parent
editor=root/"✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧩️play-app/🦀️.rs"
s=editor.read_text()
snapshot="    fn snapshot_byte_references("+s.split("    fn snapshot_byte_references(",1)[1].split("    fn mutation_byte_references(",1)[0]
query="    fn document_query("+s.split("    fn document_query(",1)[1].split("    type Snapshot",1)[0]
fixture=ticket/"🔣️block-brep-two-roots.json"
support=r"""
extern crate semio_os_kernel;
struct Representation {mesh_url:Option<String>, raw_url:Option<String>}
struct Block3dSnapshot {representations:Vec<Representation>}
struct App;
"""
tests=r"""
#[test] fn separate_unpublished_raw_root_is_not_traced(){
 let f:serde_json::Value=serde_json::from_str(include_str!(FIXTURE)).unwrap();
 let p=f["preview"].as_str().unwrap();let raw=f["raw"].as_str().unwrap();
 let snap=Block3dSnapshot{representations:vec![Representation{mesh_url:Some(p.into()),raw_url:Some(raw.into())}]};
 let mut roots=[semio_os_kernel::ByteReference{root:[0;32],byte_size:0};8];
 assert_eq!(App::snapshot_byte_references(&snap,&mut roots,&mut |_|true),Some(1));
 assert_eq!(roots[0].byte_size,819200);
 let mut out=[0u8;4096];let n=App::document_query(&snap,1,"archive-byte-references-v1",&[],&mut out,&mut |_|true).unwrap();
 let actual:serde_json::Value=serde_json::from_slice(&out[..n]).unwrap();
 assert_eq!(actual["references"],f["currentArchive"]);assert_ne!(actual["references"],f["requiredArchive"]);
 assert!(App::document_query(&snap,1,"archive-byte-references-v1",&[],&mut out,&mut |_|false).is_none());
}
""".replace("FIXTURE",json.dumps(str(fixture.resolve()),ensure_ascii=False))
build=Path("/private/tmp/claude-501/s/068211072079/scratchpad/block-build-lane/b/debug/build");generated=ticket/"🗑️generated";generated.mkdir(exist_ok=True)
with TemporaryDirectory(prefix="block-roots-",dir=generated) as folder:
 w=Path(folder);libs=w/"libs";libs.mkdir()
 for a in build.glob("*/*/out/*"):
  if a.suffix in {".rlib",".rmeta",".dylib",".so",".dll",".a"}:
   link=libs/a.name
   if not link.exists():link.symlink_to(a)
 args=["rustc","--edition=2024","-Awarnings","--test","-L",f"dependency={libs}"]
 for d,n,alias in [("semio-framework-replication-mutation","semio_framework_replication_mutation","semio_os_kernel"),("serde_json","serde_json","serde_json")]:
  choices=sorted((build/d).glob(f"*/*/lib{n}-*.rlib"),reverse=True);a=next(c for c in choices if c.with_suffix(".rmeta").is_file());args += ["--extern",f"{alias}={a}","--extern",f"{alias}={a.with_suffix('.rmeta')}"]
 (w/"test.rs").write_text(support+"impl App {\n"+snapshot+query+"}\n"+tests)
 subprocess.run(args+[str(w/"test.rs"),"-o",str(w/"test")],check=True)
 subprocess.run([str((w/"test").resolve())],check=True)
