"""🧪 Verify actual Puzzle5D root enumeration against the shared URI fixture."""
from pathlib import Path
from tempfile import TemporaryDirectory
import json, subprocess
root = Path.cwd()
editor = next((root / "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d").glob("**/✏️editor/✍️artifact-editor/🦀️.rs"))
core = root / "✏️s/🔌️plugins/🧩️puzzle/🔨️modules/🔖️byte-roots/🦀️.rs"
fixture = core.parent / "🔣️.json"
methods = editor.read_text().split("    fn snapshot_byte_references(",1)[1].split("    type Members",1)[0]
methods = "    fn snapshot_byte_references(" + methods
cases = json.loads(fixture.read_text())["cases"]
for case in cases:
    found = []
    for url in case["urls"]:
        if not url.startswith("semio-blob:"): continue
        import re
        match = re.fullmatch(r"semio-blob:([0-9a-f]{64}):([1-9][0-9]*)b", url)
        if not match or int(match[2]) > 1 << 30:
            found = None
            break
        found.append([match[1], int(match[2])])
    if found is not None:
        found.sort()
        if any(a[0] == b[0] and a[1] != b[1] for a,b in zip(found,found[1:])): found = None
    assert found == case["roots"], case["name"]
mutation_schema = next((root / "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d").glob("**/🧬️schema/🧬️mutations/🦀️.rs")).read_text()
variants = [line.strip().split("(",1)[0] for line in mutation_schema.split("pub enum Puzzle5dMutation {",1)[1].split("\n}",1)[0].splitlines() if "(" in line]
captured = {"ReplaceKindCatalogs", "CreatePart", "ChangePart3dMesh", "SpliceSceneRows", "SpliceSceneRowBatch"}
support = r'''extern crate semio_os_kernel;
#[derive(Default)] struct Representation { url:String }
#[derive(Default)] struct CatalogPart { representations:Vec<Representation> }
#[derive(Default)] struct Catalog { parts:Vec<CatalogPart> }
#[derive(Default)] struct Part3d { mesh_url:Option<String> }
#[derive(Default)] struct Part { part_3d:Part3d }
#[derive(Default)] struct Snapshot { kind_catalogs_extra:Option<Catalog>, parts:Vec<Part> }
struct Puzzle5dPlaySnapshot(Snapshot);
impl Puzzle5dPlaySnapshot { fn typed(&self)->&Snapshot { &self.0 } }
struct Replace { new_catalogs:Option<Catalog> }
struct Create { part:Part }
struct Change { new_mesh_url:Option<String> }
struct Splice { parts:Vec<Part> }
struct Batch { edits:Vec<Splice> }
enum Puzzle5dMutation { ReplaceKindCatalogs(Replace), CreatePart(Create), ChangePart3dMesh(Change), SpliceSceneRows(Splice), SpliceSceneRowBatch(Batch), Unsupported }
struct Puzzle5dPlayApp;
'''
support = support.replace("Unsupported }", "".join(f"{name}(()), " for name in variants if name not in captured) + "Unsupported }")
tests = r'''fn reference(url:&str)->String { format!("semio-blob:{}:{url}b", "a".repeat(64)) }
fn roots()->[semio_os_kernel::ByteReference;8] { [semio_os_kernel::ByteReference{root:[0;32],byte_size:0};8] }
fn part(url:&str)->Part { Part { part_3d:Part3d { mesh_url:Some(url.into()) } } }
fn catalog(url:&str)->Catalog { Catalog { parts:vec![CatalogPart { representations:vec![Representation{url:url.into()}] }] } }
#[test] fn fixture() {
 let fixture:serde_json::Value=serde_json::from_str(include_str!(FIXTURE)).unwrap();
 for case in fixture["cases"].as_array().unwrap() {
  let urls:Vec<&str>=case["urls"].as_array().unwrap().iter().map(|x|x.as_str().unwrap()).collect();
  let mut out=roots(); let actual=byte_roots::collect(urls,&mut out,&mut |_|true);
  if case["roots"].is_null() { assert!(actual.is_none(),"{}",case["name"]);continue; }
  let expected=case["roots"].as_array().unwrap(); assert_eq!(actual,Some(expected.len()));
  for (r,e) in out.iter().zip(expected) { assert_eq!(semio_os_kernel::StoredReference::line(&[(*r).into()]).unwrap(),format!("{}:{}b",e[0].as_str().unwrap(),e[1].as_u64().unwrap())); }
 }
}
#[test] fn snapshot_and_forward_inverse() {
 let a=reference("750001"); let b=format!("semio-blob:{}:4b","b".repeat(64));
 let snapshot=Puzzle5dPlaySnapshot(Snapshot {kind_catalogs_extra:Some(catalog(&a)),parts:vec![part(&b)]});
 let mut out=roots();assert_eq!(Puzzle5dPlayApp::snapshot_byte_references(&snapshot,&mut out,&mut |_|true),Some(2));assert_eq!(out[0].byte_size,750001);assert_eq!(out[1].byte_size,4);
 for u in [&a,&b] { let edit=Puzzle5dMutation::ReplaceKindCatalogs(Replace {new_catalogs:Some(catalog(u))});let mut out=roots();assert_eq!(Puzzle5dPlayApp::mutation_byte_references(&edit,&mut out,&mut |_|true),Some(1));assert_eq!(out[0].byte_size,if u==&a {750001} else {4}); }
 let create=Puzzle5dMutation::CreatePart(Create{part:part(&a)}); assert_eq!(Puzzle5dPlayApp::mutation_byte_references(&create,&mut roots(),&mut |_|true),Some(1));
 let change=Puzzle5dMutation::ChangePart3dMesh(Change{new_mesh_url:Some(b.clone())}); assert_eq!(Puzzle5dPlayApp::mutation_byte_references(&change,&mut roots(),&mut |_|true),Some(1));
 let splice=Puzzle5dMutation::SpliceSceneRows(Splice{parts:vec![part(&a)]});assert_eq!(Puzzle5dPlayApp::mutation_byte_references(&splice,&mut roots(),&mut |_|true),Some(1));
 let batch=Puzzle5dMutation::SpliceSceneRowBatch(Batch{edits:vec![Splice{parts:vec![part(&a)]},Splice{parts:vec![part(&b)]}]});assert_eq!(Puzzle5dPlayApp::mutation_byte_references(&batch,&mut roots(),&mut |_|true),Some(2));
 assert!(Puzzle5dPlayApp::mutation_byte_references(&Puzzle5dMutation::Unsupported,&mut roots(),&mut |_|true).is_none());
 assert!(Puzzle5dPlayApp::snapshot_byte_references(&snapshot,&mut roots(),&mut |_|false).is_none());
 assert!(Puzzle5dPlayApp::snapshot_byte_references(&snapshot,&mut roots()[..1],&mut |_|true).is_none());
}
'''.replace("FIXTURE", json.dumps(str(fixture), ensure_ascii=False))
build=root/".cache/b/r/m/u/l/pf7885/debug/build"
generated=Path(__file__).parent/"🗑️generated"; generated.mkdir(exist_ok=True)
with TemporaryDirectory(prefix="puzzle5d-roots-",dir=generated) as folder:
 work=Path(folder); libs=work/"libs"; libs.mkdir()
 for artifact in build.glob("*/*/out/*"):
  if artifact.suffix in {".rlib",".rmeta",".dylib",".so",".dll",".a"}:
   link=libs/artifact.name
   if not link.exists():link.symlink_to(artifact)
 args=["rustc","--edition=2024","-Awarnings","--test","-L",f"dependency={libs}"]
 for directory,name,alias in [("semio-framework-replication-mutation","semio_framework_replication_mutation","semio_os_kernel"),("serde_json","serde_json","serde_json"),("semio-framework-pack-json","semio_framework_pack_json","semio_framework_pack_json")]:
  choices=sorted((build/directory).glob(f"*/*/lib{name}-*.rlib"),reverse=True); chosen=next(c for c in choices if c.with_suffix(".rmeta").is_file()); args += ["--extern",f"{alias}={chosen}","--extern",f"{alias}={chosen.with_suffix('.rmeta')}"]
 source=support+f'#[path = "{core}"] mod byte_roots;\nimpl Puzzle5dPlayApp {{\n'+methods+'}\n'+tests
 (work/"test.rs").write_text(source);subprocess.run(args+[str(work/"test.rs"),"-o",str(work/"test")],check=True);subprocess.run([str(work/"test")],check=True)
print("Python regex oracle agreed with shared URI cases")
