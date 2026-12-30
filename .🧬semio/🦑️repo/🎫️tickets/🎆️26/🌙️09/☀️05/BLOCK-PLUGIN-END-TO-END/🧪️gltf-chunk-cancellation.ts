import { readFileSync } from "node:fs";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { normalizedOriginalModelV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🟦️.ts";
import { strict as assert } from "node:assert";
import { modelGlbStepsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🔄️conversion/🟦️.ts";
const data=Buffer.alloc(300_000), doc={asset:{version:"2.0"},meshes:[{primitives:[{attributes:{POSITION:0}}]}],accessors:[{bufferView:0,componentType:5126,count:3,type:"VEC3"}],bufferViews:[{buffer:0,byteLength:36}],buffers:[{uri:`data:application/octet-stream;base64,${data.toString("base64")}`,byteLength:data.length}]};
const bytes=new TextEncoder().encode(JSON.stringify(doc));
const steps=modelGlbStepsV1("chunk.gltf","",bytes,1_000_000);
assert.equal(steps.next().value,.2);
assert.equal(steps.next().value,.2,"base64 must yield within decoding before writing GLB");
steps.return(undefined as never);
function consume(source: typeof doc, bom = "") {
  const steps = modelGlbStepsV1("chunk.gltf", "", new TextEncoder().encode(bom + JSON.stringify(source)), 1_000_000);
  let value = steps.next(); while (!value.done) value = steps.next(); return value.value;
}
const baseline = consume(doc);
for (const bom of ["", "\uFEFF", "\uFEFF\uFEFF"]) {
  const Decoder = globalThis.TextDecoder;
  let decodes = 0;
  globalThis.TextDecoder = class extends Decoder {
    decode(input?: AllowSharedBufferSource, options?: TextDecodeOptions) {
      decodes++;
      return super.decode(input, options);
    }
  };
  try {
    assert.deepEqual(consume(doc, bom), baseline);
    assert.equal(decodes, 1, "The original glTF JSON must be decoded once");
  } finally { globalThis.TextDecoder = Decoder; }
}
assert.throws(() => consume(doc, "\uFEFF\uFEFF\uFEFF"), /model\.malformed/);
const outside = structuredClone(doc);
outside.buffers[0]!.uri = "📐".repeat(90) + "other-path";
assert.throws(() => consume(outside), (error: unknown) =>
  error instanceof Error && (error as Error & { detail?: string }).detail === "📐".repeat(80));
for (const tail of ["!AAA", "=AAA", "AA=A", "A==="]) {
  const bad = structuredClone(doc), uri = bad.buffers[0]!.uri;
  bad.buffers[0]!.uri = uri.slice(0, -4) + tail;
  assert.throws(() => consume(bad));
}
const fixture=JSON.parse(readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🧪️tests/🧫️fixtures/🔣️.json","utf8"));
for(const row of fixture.models.filter((row: any)=>row.format==="gltf")) {
 const iterator=modelGlbStepsV1(row.name,"",new TextEncoder().encode(row.text),2_000_000); let result=iterator.next(); while(!result.done) result=iterator.next();
 const glb=result.value, length=new DataView(glb.buffer,glb.byteOffset).getUint32(12,true);
 assert.deepEqual(JSON.parse(new TextDecoder().decode(glb.subarray(20,20+length))),row.glb.document);
 assert.equal(Buffer.from(glb.subarray(28+length)).toString("base64"),row.glb.binary);
 if(row.name==="tri.gltf") { globalThis.ProgressEvent ??= class extends Event {} as unknown as typeof ProgressEvent; const model=await new GLTFLoader().parseAsync(Uint8Array.from(glb).buffer,""); assert.ok(model.scene.children.length); }
}
const huge=structuredClone(doc); huge.buffers[0]!.uri=`data:application/octet-stream;base64,${Buffer.alloc(12*1024*1024).toString("base64")}`; huge.buffers[0]!.byteLength=12*1024*1024;
const controller=new AbortController(); let requested=false;
const operation=normalizedOriginalModelV1(new File([JSON.stringify(huge)],"large.gltf"),32*1024*1024,{signal:controller.signal,progress:(done,total)=>{if(!requested && done/total===.5){requested=true;setTimeout(()=>controller.abort(),0);}}});
await assert.rejects(operation, (error: unknown) => error instanceof Error && error.name === "AbortError");
assert.ok(requested);
console.log("chunk boundaries, late invalid base64, neutral GLB parity, Three.js and async cancellation passed");
