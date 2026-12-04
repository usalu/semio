/** 🧬️ Checks captured conformance identity and bounded receipt verification independently of inference. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,relative} from "node:path";
import {test} from "node:test";
import {closureFilesV1,conformanceSourceProbesV1,observeConformanceKeyV1,readBoundedConformanceStampV1,readRecordV1} from "../../🟨️.mjs";
import fixture from "./🔣️.json" with{type:"json"};

const provider={entries:["main.mjs"],schemas:["policy.json"],fixtures:{plain:"fixture.json"}};
const declare="semio.graph-inferrer.proof/1";
const code=["runner.mjs"];
const digest=text=>createHash("sha256").update(text).digest("hex");

test("held conformance Source preserves candidate precedence and key bytes",()=>{
 const root=join(tmpdir(),"source-proof"),name=path=>relative(root,path).split("\\").join("/");
 const read=path=>fixture.files[name(path)];
 const exists=path=>Object.hasOwn(fixture.files,name(path));
 const sha=path=>digest(fixture.files[path]);
 const closure=[...new Set([...closureFilesV1(provider.entries,root,read,exists),...provider.schemas,...Object.values(provider.fixtures),...code])].sort();
 assert.deepEqual(closure,fixture.ordered);
 assert.equal(observeConformanceKeyV1("proof",root,provider,code,read,sha,exists),fixture.keys[0]);
 assert.equal(observeConformanceKeyV1("proof",root,provider,code,read,sha,path=>name(path)!=="select.ts"&&exists(path)),fixture.keys[1]);
 assert.throws(()=>observeConformanceKeyV1("proof",root,provider,code,read,sha,path=>{
  if(name(path)==="select")throw Error("unproven candidate");
  return exists(path);
 }),/unproven candidate/u);
});

test("async Source admission follows the same ordered conformance probes",async()=>{
 const root=join(tmpdir(),"source-proof"),name=path=>relative(root,path).split("\\").join("/");
 const read=path=>fixture.files[name(path)],sha=path=>digest(fixture.files[path]);
 for(const index of [0,1]){
  const exists=path=>(index===0||name(path)!=="select.ts")&&Object.hasOwn(fixture.files,name(path));
  const probes=conformanceSourceProbesV1(provider.entries,root);
  for(let turn=probes.next();;){
   if(turn.done){
    const files=[...new Set([...turn.value,...provider.schemas,...Object.values(provider.fixtures),...code])].sort();
    assert.equal(digest(JSON.stringify({files:files.map(path=>[path,sha(path)]),id:"proof"})),fixture.keys[index]);
    break;
   }
   turn=probes.next(await Promise.resolve(turn.value.kind==="file"?exists(turn.value.path):read(turn.value.path)));
  }
 }
});

test("capture-only receipts share the retained stamp and refuse the wrong key or bound",()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"capture-receipts-"));
 try{
  mkdirSync(join(root,"proof"));
  const file=join(root,"proof",fixture.keys[0]+".json"),bytes=JSON.stringify(fixture.receipt);
  writeFileSync(file,bytes);
  assert.equal(readRecordV1(root,"proof",fixture.keys[0],declare)?.stamp,fixture.receipt.stamp);
  assert.equal(readBoundedConformanceStampV1(root,"proof",fixture.keys[0],declare,bytes.length),fixture.receipt.stamp);
  assert.equal(readBoundedConformanceStampV1(root,"proof",fixture.keys[0],declare,bytes.length-1),undefined);
  assert.equal(readBoundedConformanceStampV1(root,"proof",fixture.keys[1],declare,bytes.length),undefined);
  writeFileSync(file,bytes.replace(fixture.receipt.stamp,declare+"+00000000000000000000000000000000"));
  assert.equal(readBoundedConformanceStampV1(root,"proof",fixture.keys[0],declare,bytes.length),undefined);
 }finally{rmSync(root,{recursive:true});}
});
