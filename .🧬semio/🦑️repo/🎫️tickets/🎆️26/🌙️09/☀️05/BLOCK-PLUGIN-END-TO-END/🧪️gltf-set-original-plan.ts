import { encodeBrowserActorHostEffectV1, decodeBrowserActorHostEffectsV1 } from "@semio-tech/framework/browser-bundle/action-handoff/publication";
import { encodePackValue } from "@semio-tech/framework/packs";
import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { pickOriginalMedia } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/original-media-pick.ts";
import { modelFileSetV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🟦️.ts";
import { parseSignedOriginalMediaLoan } from "../../../../../../../🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/original-media.ts";
globalThis.ProgressEvent ??= class extends Event {} as unknown as typeof ProgressEvent;
const fixture=JSON.parse(readFileSync("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/📥️import/🧪️tests/file-set.json","utf8"));
const primary=new File([JSON.stringify(fixture.document)],"model.gltf");
const companion=new File([Uint8Array.from(fixture.resources[0].bytes)],fixture.resources[0].path);
const loan={operationId:"01".repeat(8),generation:"02".repeat(8),instanceId:0,documentId:"doc",baseRevision:"03".repeat(32)};
const request={kind:1,maximumFileBytes:1024*1024,loan};
assert.deepEqual(parseSignedOriginalMediaLoan(request,"doc"),request);
assert.throws(()=>parseSignedOriginalMediaLoan({...request,modelSet:true},"doc"));
const marker = "gltf-set-original-v1";
const effect = encodeBrowserActorHostEffectV1({tag:"request-file-open",val:{req:1n,params:{accept:".gltf,.bin,.png,.jpg,.jpeg",importAction:"importMesh",multiple:true,args:{tag:"some",val:encodePackValue({originalMedia:request,originalModelSet:marker})}}}});
const projected:any=decodeBrowserActorHostEffectsV1([effect])[0];
assert.equal(projected.requestFileOpen.multiple,true);
assert.equal(projected.requestFileOpen.args.originalModelSet,marker);
assert.deepEqual(parseSignedOriginalMediaLoan(projected.requestFileOpen.args.originalMedia,"doc"),request);
const originalFetch=globalThis.fetch; globalThis.fetch=(() => { throw new Error("external fetch attempted"); }) as typeof fetch;
async function trial(files:File[], maximum=1024*1024, active=()=>true) {
  const frames:any[]=[], pages:Uint8Array[]=[]; let submitted=0, finished=0;
  const exchange={ current:active, async cross(frame:any,bytes?:Uint8Array){frames.push(frame); if(bytes) pages.push(bytes.slice());} };
  const outcome=await pickOriginalMedia({...request,maximumFileBytes:maximum},exchange,async()=>[files[0]!],active,()=>({signal:new AbortController().signal,progress(){},finish(){finished++;}}),{
    async source(_file,control){const out=await modelFileSetV1(files,maximum,{signal:control.signal,progress:control.progress}); if(!("file" in out[0]!)) throw new Error(out[0]!.refusal); if(!control.current()) throw new Error("stale"); return out[0]!.file;},
    submit(){submitted++;},
  }).catch(error=>error);
  return {frames,pages,submitted,finished,outcome};
}
try {
  const ok=await trial([primary,companion]);
  assert.equal(ok.outcome,"complete"); assert.deepEqual(ok.frames.map(x=>x.kind),["begin","page","complete"]); assert.equal(ok.submitted,1); assert.equal(ok.finished,1);
  const glb=Buffer.concat(ok.pages.map(page=>Buffer.from(page))), parsed=await new GLTFLoader().parseAsync(Uint8Array.from(glb).buffer,"");
  assert.deepEqual(Array.from((parsed.scene.children[0] as any).geometry.attributes.position.array),fixture.positions);
  for(const [name,files,limit] of [["missing",[primary],1024*1024],["duplicate",[primary,companion,companion],1024*1024],["oversize",[primary,companion],32]] as const) {
    const result=await trial([...files],limit); assert.ok(result.outcome instanceof Error,name); assert.deepEqual(result.frames.map(x=>x.kind),["cancel"],name); assert.equal(result.submitted,0); assert.equal(result.finished,1);
  }
  const unsafe=structuredClone(fixture.document); unsafe.buffers[0].uri="../mesh%20data.bin";
  const result=await trial([new File([JSON.stringify(unsafe)],"model.gltf"),companion]); assert.ok(result.outcome instanceof Error); assert.deepEqual(result.frames.map(x=>x.kind),["cancel"]);
  console.log("real set resolver to one original loan: Three.js geometry, exact descriptor, missing/duplicate/oversize/unsafe cancellation passed");
} finally { globalThis.fetch=originalFetch; }
