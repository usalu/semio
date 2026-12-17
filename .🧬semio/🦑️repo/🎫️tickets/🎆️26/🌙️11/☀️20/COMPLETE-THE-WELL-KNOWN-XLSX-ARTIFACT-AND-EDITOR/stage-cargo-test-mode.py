from pathlib import Path
from hashlib import sha256
import json

ticket=Path(__file__).parent
stage=ticket/"🗑️generated"/"cargo-test-mode"
stage.mkdir(parents=True,exist_ok=True)
root=Path("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission")
expected={"🦀️.rs":"004764ccff1e0e7b18230dcb64c89406ca657a6341ad841f843878146b314e75","🟦️.ts":"2fa502913e810cd133293b185f92c63ab3b771091d480e98916ca9df6754e753","🧬️schema/🔣️.json":"74aa22d8cac883936ee8df5f9311adf46bdb5feb6b9c11fd180bf94d617de201"}
def replace(s,a,b,n=1):
 assert s.count(a)==n,(a,s.count(a),n)
 return s.replace(a,b)
def digest(b):return sha256(b).hexdigest()
original={n:(root/n).read_bytes() for n in expected}
for n,b in original.items():assert digest(b)==expected[n],n
rust=original["🦀️.rs"].decode()
rust=replace(rust,"    primary: bool,\n    emits_link: bool,","    primary: bool,\n    test_mode: bool,\n    emits_link: bool,")
rust=replace(rust,"    let mut emits_link = false;","    let mut emits_link = false;\n    let mut test_mode = false;")
rust=replace(rust,'            ("--crate-name", Some(value)) => crate_name = Some(value),','            ("--test", None) => test_mode = true,\n            ("--crate-name", Some(value)) => crate_name = Some(value),')
rust=replace(rust,'        primary: var("CARGO_PRIMARY_PACKAGE").is_some(),','        primary: var("CARGO_PRIMARY_PACKAGE").is_some(),\n        test_mode,')
rust=replace(rust,'        primary: false,\n        emits_link: false,','        primary: false,\n        test_mode: false,\n        emits_link: false,')
rust=replace(rust,r'\"primary\":{},\"emitsLink\":{}',r'\"primary\":{},\"testMode\":{},\"emitsLink\":{}')
rust=replace(rust,'json_string(&unit.manifest_dir), unit.primary, unit.emits_link,','json_string(&unit.manifest_dir), unit.primary, unit.test_mode, unit.emits_link,')
ts=original["🟦️.ts"].decode()
ts=replace(ts,'primary: boolean; emitsLink: boolean;','primary: boolean; testMode?: boolean; emitsLink: boolean;')
ts=replace(ts,'crateTypes: readonly string[]; primary: boolean; artifact: string;','crateTypes: readonly string[]; primary: boolean; testMode?: boolean; artifact: string;')
ts=replace(ts,'primary: request.primary, artifact: unitArtifactV1(request)','primary: request.primary, ...request.testMode === undefined ? {} : { testMode: request.testMode }, artifact: unitArtifactV1(request)',2)
schema=original["🧬️schema/🔣️.json"].decode()
obj=json.loads(schema)
for name in ("AdmitRequestV1","CachedRequestV1"):
 assert "testMode" not in obj["definitions"][name]["properties"]
 part=schema.index('"'+name+'":')
 pos=schema.index('      "properties": {\n',part)+len('      "properties": {\n')
 schema=schema[:pos]+'        "testMode": {\n          "type": "boolean",\n          "description": "True only when rustc received the standalone --test flag; absent means unknown. This is distinct from the target triple."\n        },\n'+schema[pos:]
obj=json.loads(schema)
assert all(obj["definitions"][n]["properties"]["testMode"]["type"]=="boolean" for n in ("AdmitRequestV1","CachedRequestV1"))
test_code = """    /// 🧪 The wire records the compiler test flag without confusing the target triple or an option value.
    #[test]
    fn reads_test_mode() {
        for (extra, expected) in [(vec!["--test"], true), (vec![], false), (vec!["--target", "wasm32-wasip2"], false), (vec!["--target=wasm32-wasip2", "--test"], true), (vec!["--cfg", "--test"], false), (vec!["--test=no"], false)] {
            let args = [vec!["--crate-name", "t", "src/test.rs"], extra].concat().into_iter().map(str::to_string).collect::<Vec<_>>();
            let unit = parse_unit(&args, &|_| None).unwrap();
            assert_eq!(unit.test_mode, expected);
            assert!(admit_line(&unit, "pass", 1, false).contains(&format!(r#""testMode":{expected}"#)));
        }
    }

"""
rust=replace(rust,"    /// 🧪️ The unit of a pipelined library compile, its externs and build-script output directory.",test_code+"    /// 🧪️ The unit of a pipelined library compile, its externs and build-script output directory.")
outputs={"🦀️.rs":rust,"🟦️.ts":ts,"🧬️schema/🔣️.json":schema}
manifest={"bases":{str(root/n):expected[n] for n in expected},"candidates":{}}
for index,(name,value) in enumerate(outputs.items()):
 filename=["scheduler.rs","broker.ts","schema.json"][index]
 (stage/filename).write_text(value)
 manifest["candidates"][str(root/name)]={"file":filename,"sha256":digest(value.encode())}
(stage/"stage.json").write_text(json.dumps(manifest,ensure_ascii=False,indent=2)+"\n")
fixture="--crate-name t src/test.rs --test\ttrue\n--crate-name t src/test.rs\tfalse\n--crate-name t src/test.rs --target wasm32-wasip2\tfalse\n--crate-name t src/test.rs --target=wasm32-wasip2 --test\ttrue\n--crate-name t src/test.rs --cfg --test\tfalse\n--crate-name t src/test.rs --test=no\tfalse\n"
(stage/"cases.tsv").write_text(fixture)
unit=rust[rust.index("/// 🧾️ The identity"):rust.index("const POST_LINK_TARGET")]
encoder=rust[rust.index("/// 🔤️ Encodes one JSON string literal."):rust.index("/// ⏱️ Milliseconds")]
harness='''use std::ffi::OsString;
use std::env;
'''+unit+encoder+'''
fn main() {
 for row in include_str!("cases.tsv").lines() {
  let (arguments, expected)=row.split_once('\\t').unwrap();
  let args=arguments.split_whitespace().map(str::to_string).collect::<Vec<_>>();
  let unit=parse_unit(&args,&|_|None).unwrap();
  assert_eq!(unit.test_mode,expected=="true","{arguments}");
  let wire=admit_line(&unit,"test",1,false);
  assert!(wire.contains(&format!(r#""testMode":{expected}"#)),"{wire}");
  assert!(wire.contains(&format!(r#""target":"{}""#,unit.target)),"{wire}");
 }
 let path=std::env::args().nth(1).unwrap();
 std::fs::write(&path,"--crate-name\\nt\\nsrc/test.rs\\n--target\\nwasm32-wasip2\\n--test\\n").unwrap();
 let args=vec![OsString::from(format!("@{path}"))];
 let unit=parse_unit(&expand_admission_arguments(&args).unwrap(),&|_|None).unwrap();
 assert!(unit.test_mode);assert_eq!(unit.target,"wasm32-wasip2");
 std::fs::remove_file(path).unwrap();
 println!("Rust parser and wire cases passed");
}
'''
(stage/"parser-test.rs").write_text(harness)
print(stage)
