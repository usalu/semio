import {expect,test} from "vitest";
import colors from "./🧫️remodel-world-colours.json";
import {createWorldPictureOwnerV1,drawableInlineWorldV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🖼️thumbnail/🌐️browser/world-picture-owner.ts";
const scene={cameraJson:"{}",selectionJson:"{}",meshesJson:JSON.stringify([{id:"mesh",data:{positions:[0,0,0,1,0,0,0,1,0],indices:[0,1,2]}}]),instancesJson:JSON.stringify([{id:"one",meshId:"mesh"}])};
function fixture(compare:()=>Promise<boolean>=async()=>true){
 const owner=createWorldPictureOwnerV1(compare),surface={dataset:{worldGeometryRevision:"1"}},canvas={dataset:{worldGeometryRevision:"1",worldGeometryDrawnIds:"[\"one\"]"},closest:()=>surface},element={querySelector:()=>canvas} as never;
 const capture=async()=>new Blob([new Uint8Array([1,2,3])],{type:"image/png"});const off=owner.registry.show(()=>{const job=owner.snapshot();return job?{documentId:job.documentId,windowId:job.windowId,surfaceId:"surface",controllerId:"owner",scene:job.scene,camera:{} as never,element,drawn:true,capture}:null});const unsub=owner.subscribe(()=>owner.registry.touch());
 return {owner,canvas,off,unsub};
}
test("a picture needs a live host and exact drawn owner, and compares a masked control",async()=>{
 let proofs=0;const {owner,off,unsub}=fixture(async()=>{proofs++;return true});expect(await owner.capture(scene as never,"model",new AbortController().signal)).toBeNull();const unmount=owner.mount("de","native");
 expect(Array.from((await owner.capture(scene as never,"model",new AbortController().signal))!)).toEqual([1,2,3]);expect(proofs).toBe(1);expect(owner.snapshot()).toBeNull();off();unsub();unmount();
});
test("host retirement immediately cancels a picture before a window mounts",async()=>{
 const owner=createWorldPictureOwnerV1(),unmount=owner.mount("en","native"),work=owner.capture(scene as never,"model",new AbortController().signal);unmount();expect(await work).toBeNull();expect(owner.snapshot()).toBeNull();
});
test("missing exact frame receipt or identical control cannot produce a picture",async()=>{
 const a=fixture(async()=>false),unmount=a.owner.mount("en","native");expect(await a.owner.capture(scene as never,"model",new AbortController().signal)).toBeNull();a.off();a.unsub();unmount();
 const b=fixture(),unmountB=b.owner.mount("en","native"),abort=new AbortController();b.canvas.dataset.worldGeometryDrawnIds="[]";const work=b.owner.capture(scene as never,"model",abort.signal);abort.abort();expect(await work).toBeNull();b.off();b.unsub();unmountB();
});
test("owner retirement during pixel proof discards the result",async()=>{
 let finish!:(value:boolean)=>void,entered!:()=>void;const started=new Promise<void>(resolve=>{entered=resolve}), f=fixture(()=>{entered();return new Promise(resolve=>{finish=resolve})}),unmount=f.owner.mount("en","native"),work=f.owner.capture(scene as never,"model",new AbortController().signal);await started;unmount();finish(true);expect(await work).toBeNull();f.off();f.unsub();
});
test("only a real inline mesh with an instance can enter the picture owner",()=>{
 expect(drawableInlineWorldV1(scene)).not.toBeNull();expect(drawableInlineWorldV1({...scene,instancesJson:"[]"})).toBeNull();expect(drawableInlineWorldV1({...scene,meshesJson:JSON.stringify([{id:"mesh",content:"outside"}])})).toBeNull();expect(drawableInlineWorldV1({...scene,meshesJson:"{"})).toBeNull();expect(drawableInlineWorldV1({...scene,instancesJson:JSON.stringify([{meshId:"mesh",rotation:[0,0,0]}])})).toBeNull();expect(drawableInlineWorldV1({...scene,instancesJson:JSON.stringify([{meshId:"mesh",scale:[0,0,0]}])})).toBeNull();
});

test("the authored colour channel reaches the picture owner only as opaque RGBA",()=>{
 const fixture=colors.cases[0]; const row=(values:readonly number[])=>({...scene,meshesJson:JSON.stringify([{id:"mesh",data:{positions:fixture.positions,indices:[0,1,2],colors:values}}])});
 expect(drawableInlineWorldV1(row(fixture.colors))).toBeNull();
 expect(drawableInlineWorldV1(row(fixture.expected))).not.toBeNull();
});
