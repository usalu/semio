import assert from "node:assert/strict";
import { readFile, lstat } from "node:fs/promises";
import { join } from "node:path";
import { parsePatch, applyPatch } from "diff";
import Ajv from "ajv";

const ticket=import.meta.dirname,generated=join(ticket,"🗑️generated"),sha=(x:Uint8Array|string)=>Bun.SHA256.hash(x,"hex");
const pins={
  base:"c872240f5205b245eb30470bbdff8ad0d0fd01b49640ca29f931fdc9dcb463ec",
  source:"94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01",
  implementationDescriptor:"b6ee05518baf6a8ace0ee1455c408941da56c08023addddc32659a68098b11fe",
  implementationPatch:"d82ce471bd10abf371a9b67559310b86d9a20d43174a90da58da1dde594418f4",
  testDescriptor:"72f39ed548cf8b25d3a7ac03f45e261133ac767b193fbfd087d3a5fda77c10ef",
  testPatch:"aef2c60ca05147f624a5d95c09381fc6a2026ce7009f4d5efc5711553c29c10b",
};
const get=async(path:string,pin:string)=>{const bytes=await readFile(path);assert.equal(sha(bytes),pin,path);return bytes;};
const [baseBytes,sourceBytes,implDescBytes,implPatch,testDescBytes,testPatch,schemaBytes]=await Promise.all([
  get(join(generated,"bim-release-review-r09-ifc-c872240f5205b245eb30.json"),pins.base),
  get(join(generated,"bim-candidate-source-1625.json"),pins.source),
  get(join(generated,"bim-ifc-lturn-patch","patch-stage.json"),pins.implementationDescriptor),
  get(join(generated,"bim-ifc-lturn-patch","input.patch"),pins.implementationPatch),
  get(join(generated,"bim-ifc-lturn-native-tests","patch-stage.json"),pins.testDescriptor),
  get(join(generated,"bim-ifc-lturn-native-tests","input.patch"),pins.testPatch),
  get(join(ticket,"bim-source-layer-review.schema.json"),"f213544f6eadbd4510e0708e50e6620a5b702cedf13118c5a8dc3e5481d9a536"),
]);
const base=JSON.parse(baseBytes.toString()),source=JSON.parse(sourceBytes.toString()),impl=JSON.parse(implDescBytes.toString()),tests=JSON.parse(testDescBytes.toString());
const valid=new Ajv().compile(JSON.parse(schemaBytes.toString()));
assert.ok(valid(base),JSON.stringify(valid.errors));
assert.equal(new Set(base.changes.map((row:any)=>row.path)).size,base.changes.length);
const prefix="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/",testPrefix=prefix+"🚪️io/📥️import/🏗️ifc/🧪️tests/🔬️unit/";
const expectedImpl=[prefix+"🚪️io/📥️import/🏗️ifc/📖️reader/🦀️.rs",prefix+"🚪️io/📥️import/🏗️ifc/🪜️circulation/🦀️.rs",prefix+"🚪️io/📥️import/🏗️ifc/🏗️elements/🦀️.rs",prefix+"🚪️io/📤️export/🗒️notes/🦀️.rs"];
const expectedTests=[testPrefix+"🦀️.rs",testPrefix+"lturn-m.ifc",testPrefix+"lturn-mm.ifc"];
const exists=async(p:string)=>{try {await lstat(p);return true;}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return false;throw error;}};
type Row={stage:"guest"|"host";path:string;before:string|null;after:string;source?:"live"|"object"};
async function proof(testOverride?:unknown, extraRows:Row[] = []) {
  const descriptor=testOverride??tests;
  assert.equal(impl.schema,"semio.bim.source-patch-stage/v1");
  assert.equal(impl.baseReviewSha256,pins.base);
  assert.equal(impl.patchSha256,sha(implPatch));
  assert.equal((descriptor as any).schema,"semio.bim.source-patch-stage/v1");
  assert.equal((descriptor as any).baseReviewSha256,pins.base);
  assert.equal((descriptor as any).requiresPatchSha256,impl.patchSha256);
  assert.equal((descriptor as any).patchSha256,sha(testPatch));
  const rows=new Map<string,Row>([...base.changes,...extraRows].map((row:Row)=>[row.path,{...row}]));
  const images=new Map<string,string>();
  const touched=new Set<string>();
  for(const [stage,patch,expected] of [[impl,implPatch,expectedImpl],[descriptor,testPatch,expectedTests]] as const) {
    const sections=parsePatch(patch.toString());
    assert.deepEqual((stage as any).files.map((row:any)=>row.path),expected);
    assert.equal(sections.length,expected.length);
    for(const [index,section] of sections.entries()) {
      const row=(stage as any).files[index],path=row.path as string,parent=rows.get(path);
      assert.ok(!touched.has(path)&&!path.includes("\\")&&!path.includes(":")&&path.split("/").every((part:string)=>part&&part!=="."&&part!==".."));
      assert.ok(Buffer.byteLength(join(source.root,path))<=256);
      assert.equal(section.newFileName,"b/"+path);
      let before:string;
      if(row.pre===null) {
        assert.equal(section.oldFileName,"/dev/null");
        assert.ok(!parent&&!images.has(path)&&!await exists(join(source.root,path)),"New fixture already exists: "+path);
        before="";
      } else {
        assert.equal(section.oldFileName,"a/"+path);
        assert.ok(/^[a-f0-9]{64}$/.test(row.pre));
        const object=parent?.source==="object"?join(generated,"sheet-objects",parent.after):join(source.root,path);
        if(parent)assert.equal(parent.source,"object","Only immutable selected object inputs are accepted");
        before=(await readFile(object)).toString();
        assert.equal(sha(before),row.pre,"Candidate preimage differs: "+path);
      }
      const edited=applyPatch(before,section,{fuzzFactor:0});
      assert.equal(typeof edited,"string","Patch does not apply: "+path);
      assert.equal(sha(edited as string),row.post,"Candidate after-image differs: "+path);
      images.set(path,edited as string);
      rows.set(path,parent?{...parent,after:row.post,source:"object"}:{stage:"guest",path,before:row.pre,after:row.post,source:"object"});
      touched.add(path);
    }
  }
  assert.equal(touched.size,7);
  assert.equal(sha(images.get(expectedTests[1])!),"54c4aac05e8a68c047d7e6d200ebb02d3ba6eefe188363bb19ba8bf95ef06b9f");
  assert.equal(sha(images.get(expectedTests[2])!),"2de1ca2f6b4a688f99c7d959bd10a081f8b4f611bfa73b9df24ee1fc1b3350d8");
  const candidate={schema:base.schema,changes:[...rows.values()]};
  assert.ok(valid(candidate),JSON.stringify(valid.errors));
  assert.ok(candidate.changes.some((row:Row)=>row.stage==="guest")&&candidate.changes.some((row:Row)=>row.stage==="host"));
  const bytes=Buffer.from(JSON.stringify(candidate,null,2)+"\n");
  return {reviewSha256:sha(bytes),changes:candidate.changes.length,newFiles:2,verifiedPaths:touched.size};
}
const good=await proof();
const badDependency=structuredClone(tests);badDependency.requiresPatchSha256="0".repeat(64);await assert.rejects(proof(badDependency));
const badCreation=structuredClone(tests);badCreation.files[1].pre="0".repeat(64);await assert.rejects(proof(badCreation));
const collision:Row={stage:"guest",path:expectedTests[1],before:null,after:"1".repeat(64),source:"object"};await assert.rejects(proof(tests,[collision]));
console.log(JSON.stringify({proof:good,negativeChecks:3,published:false}));
