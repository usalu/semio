import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import vectors from "../🧪️vectors.json" with {type:"json"};
import {READY_NATIVE_INPUT_POLICY_V1,READY_NATIVE_INPUT_RECORD_V1,readyNativeDepInfoPathsV1,readyNativeInputDigestV1,readyNativeInputRecordV1,readyNativeInputsV1,readyNativeInputTextV1,readyRustTokensV1,type ReadyNativeInputsV1} from "../🟦️.ts";

/** 🦀️ Contract: the native inputs, their state and their digest, read from real trees, equal the expectations of the language-agnostic vectors and an independent Python implementation over them.
 * @see ../🧬️schema/🔣️.json */
const here=join(import.meta.dir,"..");
const oracle=()=>{const run=spawnSync("python3",["-I",join(here,"🐍️.py"),join(here,"🧬️schema","🔣️.json"),join(here,"🧪️vectors.json")],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout);};
const tree=(files:Readonly<Record<string,string>>,run:(root:string)=>void)=>{
 const root=mkdtempSync(join(tmpdir(),"ready-native-inputs-"));
 try{for(const [path,text] of Object.entries(files)){const file=join(root,...path.split("/"));mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);}run(root);}
 finally{rmSync(root,{recursive:true,force:true});}
};
const refused=(run:()=>unknown)=>{try{return run();}catch{return {refused:true};}};

test("the Python model reaches every expectation of the vectors",()=>{
 const seen=oracle();
 expect(seen.cases).toEqual(vectors.cases.map(row=>row.expect));
 expect(seen.digests).toEqual(vectors.digests.map(row=>row.expect));
 expect(seen.depInfo).toEqual(vectors.depInfo.map(row=>row.expect));
});

test("the inputs and their digest read from a real tree equal the vectors, and the comparisons hold",()=>{
 const seen=new Map<string,ReadyNativeInputsV1&{digest:string}>();
 for(const row of vectors.cases)tree(row.tree as Readonly<Record<string,string>>,root=>{
  const inputs=readyNativeInputsV1(root),digest=readyNativeInputDigestV1(root,inputs.paths);
  expect({...inputs,digest},row.name).toEqual(row.expect as never);
  seen.set(row.name,{...inputs,digest});
 });
 for(const row of vectors.comparisons){const a=seen.get(row.a)!,b=seen.get(row.b)!;expect(a.state===b.state&&a.digest===b.digest,`${row.a} ${row.b}`).toBe(row.same);}
});

test("the digest over explicit inputs is the same from a directory and from a reader, whatever the separator, and refuses a path outside the tree",()=>{
 const seen=new Map<string,unknown>();
 for(const row of vectors.digests)tree(row.files as Readonly<Record<string,string>>,root=>{
  const files=row.files as Readonly<Record<string,string>>,reader={hash:(path:string)=>files[path]===undefined?undefined:createHash("sha256").update(files[path]!).digest("hex")};
  const fromRoot=refused(()=>({digest:readyNativeInputDigestV1(root,row.inputs)}));
  expect(fromRoot,row.name).toEqual(row.expect as never);
  expect(refused(()=>({digest:readyNativeInputDigestV1(reader,row.inputs)})),row.name).toEqual(row.expect as never);
  seen.set(row.name,fromRoot);
 });
 for(const row of vectors.digestComparisons)expect(JSON.stringify(seen.get(row.a))===JSON.stringify(seen.get(row.b)),`${row.a} ${row.b}`).toBe(row.same);
});

test("a release records exactly the dep-info paths inside its root and outside build output, on POSIX and Windows spellings",()=>{
 for(const row of vectors.depInfo)expect(readyNativeDepInfoPathsV1(row.root,row.sources),row.name).toEqual(row.expect);
});

test("the record of a release holds the Rust sources and the dep-info paths of its tree with their digest, reads back as known inputs and refuses a record without a source digest",()=>{
 const files={"🧰️framework/🔨️modules/a/🦀️.rs":'include_str!("../../📖️texts/🔣️.json")',"🧰️framework/📖️texts/🔣️.json":"{}","🧰️framework/🔨️modules/a/🧬️schema/🔣️.json":"{}","Cargo.lock":"lock"};
 tree(files,root=>{
  const record=readyNativeInputRecordV1({root,source:"a".repeat(64),sources:[join(root,"🧰️framework","📖️texts","🔣️.json"),"/toolchain/lib.rs"]});
  expect(record.inputs).toEqual(["Cargo.lock","🧰️framework/📖️texts/🔣️.json","🧰️framework/🔨️modules/a/🦀️.rs"]);
  expect(record.digest).toBe(readyNativeInputDigestV1(root,record.inputs));
  const file=join(root,...READY_NATIVE_INPUT_RECORD_V1.split("/"));mkdirSync(dirname(file),{recursive:true});writeFileSync(file,JSON.stringify(record));
  expect(readyNativeInputsV1(root)).toEqual({state:"known",paths:record.inputs});
  expect(()=>readyNativeInputRecordV1({root,source:"zz",sources:[]})).toThrow("invalid");
 });
});

test("the state of the inputs, and everything the scan cannot follow, is said in English and German",()=>{
 const stage=READY_NATIVE_INPUT_POLICY_V1.stage;
 for(const [inputs,en,de] of [[{state:"unknown",reason:"absent",paths:[],unfollowed:[]},"native inputs unknown, building once to learn them","native Eingaben unbekannt, es wird einmal gebaut"],[{state:"unknown",reason:"invalid",paths:[],unfollowed:[]},"is invalid","ist ungültig"],[{state:"unknown",reason:"absent",paths:[],unfollowed:["a.rs:3","b.rs:1"]},"2 embeddings or build-script inputs cannot be followed from literal paths","2 Einbettungen oder Build-Skript-Eingaben lassen sich nicht über wörtliche Pfade verfolgen"],[{state:"known",paths:["a.rs"]},"input count 1","Anzahl Eingaben 1"]] as const){
  const line=readyNativeInputTextV1(inputs as ReadyNativeInputsV1,stage);
  expect(line).toContain(en);expect(line).toContain(de);expect(line).toContain(stage);expect(line).not.toContain("{");
 }
});

test("the Rust tokens keep string literals unescaped and drop comments and character literals, so text in a string is never code",()=>{
 const tokens=readyRustTokensV1('let a=\'"\';/* /* nested */ include_str!("c") */ let b=b"x\\\"y";let c=r##"raw "# still"##;// include_str!("d")\nlet e:&\'static str="t\\u{1F980}\\x41\\\n   z";');
 expect(tokens.filter(token=>token.kind==="text").map(token=>token.value)).toEqual(['x"y','raw "# still',"t🦀Az"]);
 expect(tokens.some(token=>token.value==="include_str")).toBe(false);
});
