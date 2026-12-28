"""🧪 Exercise the actual Puzzle5D geometry bundle reader with isolated model stand-ins."""
import os
from pathlib import Path

ticket = Path(__file__).parent
original = (ticket / "🐍️verify-portable-catalog.py").read_text()
geometry = next(Path("✏️s/🔌️plugins/🧩️puzzle").glob("**/📥️snapshot-import/🧬️geometry/🦀️.rs"))
codec = Path("✏️s/🔌️plugins/🧱️block/🔨️modules/🔀️exchange/🖐️5d/🧬️schema/🦀️.rs").resolve()
reader = geometry.read_text().split("fn text(value:", 1)[1].split("\n#[cfg(test)]", 1)[0]
reader = "fn text(value:" + reader
standins = r'''use semio_framework_pack_json::Value;
use std::collections::BTreeMap;
#[derive(Default, Debug)] struct Puzzle5dAttribute { key:String, value:String, definition:Option<String> }
#[derive(Default, Debug)] struct Puzzle5dAuthor { id:String, name:String, email:Option<String> }
#[derive(Default, Debug)] struct Puzzle5dBlockRule { id:String, source:String, target:String, bidirectional:bool }
#[derive(Default, Debug)] struct Puzzle5dBlockSource { camera2d:[f64;3], camera3d:[f64;7], description:String, variant:Option<String>, compatibility:Vec<Puzzle5dBlockRule> }
#[derive(Default, Debug)] struct Puzzle5dCatalogGripKind { id:String, name:String, label:Option<String>, color:String, default_rope_kind:String }
#[derive(Default, Debug)] struct Puzzle5dGripTemplate { id:String, grip_kind:Option<String>, angle_2d:Option<f64>, radius_2d:Option<f64>, point:[f64;3], direction:[f64;3], radius:Option<f64> }
#[derive(Default, Debug)] struct Puzzle5dKindPresentation2d { shape:Option<String>, radius:Option<f64>, width:Option<f64>, height:Option<f64>, color:Option<String>, icon_kind:Option<String> }
#[derive(Default, Debug)] struct Puzzle5dKindPresentation3d { orientation:Option<[f64;4]>, scale:Option<[f64;3]> }
#[derive(Default, Debug)] struct Puzzle5dRepresentation { id:String, name:String, url:String, tags:Vec<String>, lod:Option<String>, attributes:Vec<Puzzle5dAttribute>, description:String }
#[derive(Default, Debug)] struct Puzzle5dCatalogPartKind { id:String, name:String, label:String, description:String, icon:String, unit:String, presentation_2d:Option<Puzzle5dKindPresentation2d>, presentation_3d:Option<Puzzle5dKindPresentation3d>, grips:Vec<Puzzle5dGripTemplate>, representations:Vec<Puzzle5dRepresentation>, block_source:Option<Puzzle5dBlockSource>, attributes:Vec<Puzzle5dAttribute>, authors:Vec<Puzzle5dAuthor> }
#[derive(Default, Debug)] struct Puzzle5dKindCatalogs { parts:Vec<Puzzle5dCatalogPartKind>, grips:Vec<Puzzle5dCatalogGripKind> }
'''
helper = (ticket / "🧪️stored-puzzle-projections.rs").read_text()
helper = helper.replace('Representation { id: "stored".into(), name: "Stored".into(), mesh_url: Some(source.clone()), ..Default::default() }', 'Representation { id: "stored".into(), name: "Stored".into(), mesh_url: Some(source.clone()), tags: vec!["detail".into(), "müller".into()], lod: Some("fine".into()), description: "Authored mesh".into(), attributes: vec![Attribute { key: "material".into(), value: "stone".into(), definition: Some("local".into()) }], ..Default::default() }')
helper = helper.replace('part_kind: kind(), representations: rows(), ..Default::default()', 'part_kind: kind(), representations: rows(), authors: vec![Author { id: "author".into(), name: "Ada".into(), email: Some("ada@example.test".into()) }], attributes: vec![Attribute { key: "finish".into(), value: "smooth".into(), definition: None }], ..Default::default()')
helper = helper.replace('std::fs::write(output.with_extension("producer5d.zip"), block5d).unwrap();', r'''    let decoded = prepare_block5d_geometry_bundle(&block5d).unwrap();
    let part = &decoded.parts[0];
    assert_eq!((&part.id[..], &part.name[..]), ("block", "Authored"));
    assert_eq!(part.attributes[0].key, "finish");
    assert_eq!(part.attributes[0].value, "smooth");
    assert_eq!(part.authors[0].name, "Ada");
    assert_eq!(part.authors[0].email.as_deref(), Some("ada@example.test"));
    assert_eq!(part.representations.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["empty", "stored", "web"]);
    let row = &part.representations[1];
    assert_eq!(row.url, bundle::mesh_data_url(mesh).unwrap());
    assert_eq!(row.tags, ["detail", "müller"]);
    assert_eq!(row.lod.as_deref(), Some("fine"));
    assert_eq!(row.description, "Authored mesh");
    assert_eq!((&row.attributes[0].key[..], &row.attributes[0].value[..], row.attributes[0].definition.as_deref()), ("material", "stone", Some("local")));
    assert_eq!(part.representations[2].url, "/mesh/shared.glb");
    std::fs::write(output.with_extension("producer5d.zip"), block5d).unwrap();
''')
assert '    if let Ok(storage_url) = std::env::var("SEMIO_TEST_STORAGE_URL") {' in helper
helper = helper.replace('    if let Ok(storage_url) = std::env::var("SEMIO_TEST_STORAGE_URL") {', '''    if let Ok(storage_url) = std::env::var("SEMIO_TEST_STORAGE_URL") {
        let mut browser5d = hybrid;
        browser5d.representations[1].mesh_url = Some(storage_url.clone());
        let plan5d = writer5d::puzzle5d_geometry_plan(&browser5d, [0xbb; 32]).unwrap();
        std::fs::write(output.with_extension("browser5d-plan.json"), plan5d.to_string()).unwrap();
''')
checks = helper.split("    let decoded = prepare_block5d_geometry_bundle(&block5d).unwrap();", 1)[1].split('    std::fs::write(output.with_extension("producer5d.zip")', 1)[0]
reader_check = "\nfn check_browser5d(block5d: &[u8], mesh: &[u8]) {\n    let decoded = prepare_block5d_geometry_bundle(block5d).unwrap();" + checks + "}\n"
needle = "    source += f'include!(\"{helper}\");\\n'"
replacement = "    source += f'#[path = \"{codec}\"] mod codec;\\n' + standins + reader + \"\\n\" + helper_text"
assert needle in original
original = original.replace(needle, replacement)
original = original.replace('constants_start = source.index("pub mod standards")', '''source += reader_check
source = source.replace("    let path = args.next().unwrap();", """    let path = args.next().unwrap();
    if path == "--puzzle5d" {
        let bytes = std::fs::read(args.next().unwrap()).unwrap();
        let mesh = std::fs::read(args.next().unwrap()).unwrap();
        check_browser5d(&bytes, &mesh);
        return;
    }""")
constants_start = source.index("pub mod standards")''')
anchor = '        print("Browser retained ZIP delivery passed the actual Puzzle3D reader and independent Python ZIP oracle")'
addition = '''        plan5d_path = roundtrip.with_suffix(".browser5d-plan.json")
        plan5d = json.loads(plan5d_path.read_bytes())
        assert plan5d["revision"] == "bb" * 32
        assert [entry["reference"] for entry in plan5d["entries"][1:]] == [storage_url]
        browser5d = directory / "browser5d.zip"
        subprocess.run(["bun", str(browser), plan5d_path, glb, browser5d], check=True)
        with zipfile.ZipFile(browser5d) as archive:
            assert archive.namelist() == ["catalog.json", "meshes/1.glb"]
            assert archive.testzip() is None
            assert archive.read("catalog.json") == plan5d["entries"][0]["text"].encode()
            assert archive.read("meshes/1.glb") == mesh
        subprocess.run([binary, "--puzzle5d", browser5d, glb], check=True)
        print("Actual Block5D plan and browser ZIP passed the actual Puzzle5D reader")
'''
assert anchor in original
original = original.replace(anchor, anchor + "\n" + addition)

original = original.replace('directory = Path(output)', 'directory = Path(output)')
os.environ.setdefault("SEMIO_PORTABLE_RUST_BUILD", str(Path(".cache/b/r/m/u/l/pf7885/debug/build").resolve()))
namespace = {"__file__": str(ticket / "🐍️verify-portable-catalog.py"), "codec": codec, "standins": standins, "reader": reader, "helper_text": helper, "reader_check": reader_check}
exec(compile(original, str(ticket / "🐍️verify-portable-catalog.py"), "exec"), namespace)
