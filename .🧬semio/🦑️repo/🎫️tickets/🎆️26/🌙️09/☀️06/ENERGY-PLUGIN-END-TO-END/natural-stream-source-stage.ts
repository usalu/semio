
import { readFile,writeFile } from "node:fs/promises";
import { resolve,dirname,relative } from "node:path";
import {createRustSourceAnalysisV1,readRustSourceClosureV1,rustSourceCountsV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const [owner,test]=["🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts/🦀️.rs","🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts/🧪️tests/🔬️streamed-decode/🦀️.rs"];
const root=resolve("."), app=dirname(owner);
const before=await readFile(owner,"utf8"), oldTest=await readFile(test,"utf8");
const anchor=String.raw`    if receiving.is_some() { return Ok(true); }
    let length = match (bytes.as_ref(), paged.as_ref().and_then(|source| source.original())) {
        (Some(bytes), None) => bytes.len(),
        (None, Some(pages)) => pages.len(),
        _ => return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "missing original natural-file source").into()),
    };`;
const guard=String.raw`    if receiving.is_some() {
        if bytes.is_some() || paged.is_some() {
            return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "natural-file source and decoder both occupied").into());
        }
        return Ok(true);
    }
    let missing = || ValueError::literal(ValueRefusalKind::InvalidValue, "missing original natural-file source");
    let length = match (bytes.as_ref(), paged.as_ref()) {
        (Some(bytes), None) => bytes.len(),
        (None, Some(pages)) => pages.original().ok_or_else(missing)?.len(),
        (Some(_), Some(_)) => return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "two original natural-file sources").into()),
        (None, None) => return Err(missing().into()),
    };`;
const testOnly=process.argv.includes("--mount-test");
if((testOnly?before.split(guard):before.split(anchor)).length!==2||oldTest.includes("fn streamed_admission_rejects_split_owners"))throw Error("stream declaration anchor moved");
const newOwner=testOnly?before:before.replace(anchor,guard);
const nativeTest=String.raw`
#[test]
fn streamed_admission_rejects_split_owners_before_constructing_the_stream() {
    let contract = semio_framework::ToolExecutionContract::resumable(1, 8192, 4, 1024, 7500, 1, 1);
    let mut caller = caller();
    let mut receiving = Some(NaturalFileDecodeOwner::Controlled(Box::new(Demanding {
        demand: Default::default(), entered: Arc::new(AtomicUsize::new(0)),
    })));
    let mut bytes = Some(vec![7]);
    let mut pages = None;
    let never_build = || -> Box<dyn NaturalFileStream<usize>> { panic!("unexpected decoder construction") };

    caller.turn(grant(), |cx| {
        let refusal = admit_streamed_natural_decode(&mut bytes, &mut pages, contract, never_build, &mut receiving, cx);
        assert!(refusal.is_err());
        assert_eq!(bytes.as_deref(), Some([7].as_slice()));
        assert!(receiving.is_some());
        bytes = None;
        assert!(admit_streamed_natural_decode(&mut bytes, &mut pages, contract, never_build, &mut receiving, cx)?);
        Ok::<(), OriginalTurnFailure>(())
    }).unwrap();

    receiving = None;
    bytes = Some(vec![8]);
    pages = Some(NaturalFilePagedSource::empty());
    caller.turn(grant(), |cx| {
        assert!(admit_streamed_natural_decode(&mut bytes, &mut pages, contract, never_build, &mut receiving, cx).is_err());
        assert_eq!(bytes.as_deref(), Some([8].as_slice()));
        assert!(pages.is_some());
        assert!(receiving.is_none());
        Ok::<(), OriginalTurnFailure>(())
    }).unwrap();
    caller.retire(grant());
}
`;
const overlay=new Map([[owner,newOwner],[test,oldTest.trimEnd()+"\n\n"+nativeTest.trimStart()]]);
const cfg=["target_arch=aarch64","target_os=macos","target_family=unix","target_vendor=apple","unix","target_pointer_width=64","target_endian=little","panic=abort","test","debug_assertions",..."8 16 32 64 ptr".split(" ").map(x=>"target_has_atomic="+x)];
const inputs=await readRustSourceClosureV1([resolve(app,"🦀️.rs")],root,cfg,async path=>{
 const key=relative(root,path);
 if(overlay.has(key))return Buffer.from(overlay.get(key));
 try{return await readFile(path)}catch(error){if(error.code==="ENOENT")return null;throw error;}
},{manifestDirectory:resolve(app,"📦️packages/🦀️rust"),generated(){},compilerGenerated(){}},createRustSourceAnalysisV1(),false);
const counts=rustSourceCountsV1(inputs);console.log(JSON.stringify(counts));
if(counts.bytes>262144||counts.lines>4000||counts.files>32)throw Error("decl-app native test source cap");
const Parser=(await import("web-tree-sitter")).default;
await Parser.init();
const parser=new Parser();
parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
for(const [path,data] of overlay){
 if(parser.parse(data).rootNode.hasError())throw Error("Rust grammar at "+path);
 if(resolve(path).length>256)throw Error("absolute source path length "+path);
}
if(process.argv.includes("--mount")||process.argv.includes("--mount-source")||testOnly){
 if(await readFile(owner,"utf8")!==before||await readFile(test,"utf8")!==oldTest)throw Error("source drift before mount");
 const selected=process.argv.includes("--mount-source")?[[owner,newOwner]]:testOnly?[[test,overlay.get(test)]]:[...overlay];
 for(const [path,data] of selected)await writeFile(path,data);
 for(const [path,data] of selected)if(await readFile(path,"utf8")!==data)throw Error("source drift after mount");
 console.log("Mounted reviewed source paths",selected.length);
}
