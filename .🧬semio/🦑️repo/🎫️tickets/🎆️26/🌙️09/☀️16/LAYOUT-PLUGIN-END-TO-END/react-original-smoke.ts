import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import { JsonLayersCanvasSession } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🗂️layers-session/🟦️.ts";
const fixture=JSON.parse(readFileSync("🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/🖼️canvas2d-raster-order/🔣️.json","utf8"));
const bytes=Uint8Array.from(Buffer.from(fixture.layers[1].dataUrl.split(",")[1],"base64"));
const hash=fixture.originalAddress;let current=true,opened=0,closed=0,painted=0;
const port={isCurrent:()=>current,open:async()=>{opened++;return {hash,length:bytes.length,read:async(offset:number,length:number)=>bytes.slice(offset,offset+length),cancel:()=>{closed++}}}};
const OldImage=globalThis.Image;globalThis.Image=class {decoding="";src="";naturalWidth=1;naturalHeight=1;complete=true;decode(){return Promise.resolve()}removeAttribute(){this.src=""}} as unknown as typeof Image;
const ctx=new Proxy({canvas:{width:20,height:20},getTransform:()=>({a:1,b:0,c:0,d:1,e:0,f:0}),drawImage:()=>{painted++}},{get(target,key){return key in target?target[key as keyof typeof target]:()=>{}},set(){return true}});
const canvas={width:20,height:20,getContext:()=>ctx} as unknown as HTMLCanvasElement;
let layers=[{documentOriginal:{linkId:"image",hash},x:0,y:0,width:1,height:1}];
const live=new JsonLayersCanvasSession(()=>JSON.stringify(layers),{x:0,y:0,zoom:1},()=>{},undefined,undefined,undefined,undefined,undefined,port);
await live.attachCanvas(canvas,20,20,1);
for(let i=0;i<100 && painted===0;i++)await new Promise(r=>setTimeout(r,1));
assert.equal(opened,1);assert.equal(closed,1);assert.ok(painted>0);
layers=[];live.renderFrame();live.detachGpu();current=false;
let resolvePage!:(page:Uint8Array)=>void;let lateClosed=0;
const latePort={isCurrent:()=>true,open:async()=>({hash,length:bytes.length,read:()=>new Promise<Uint8Array>(resolve=>{resolvePage=resolve}),cancel:()=>{lateClosed++}})};
let lateLayers=[{documentOriginal:{linkId:"late",hash},x:0,y:0,width:1,height:1}];
const late=new JsonLayersCanvasSession(()=>JSON.stringify(lateLayers),{x:0,y:0,zoom:1},()=>{},undefined,undefined,undefined,undefined,undefined,latePort);
const prior=painted;await late.attachCanvas(canvas,20,20,1);
for(let i=0;i<100 && !resolvePage;i++)await new Promise(r=>setTimeout(r,1));
lateLayers=[];late.renderFrame();resolvePage(bytes);
for(let i=0;i<100 && lateClosed===0;i++)await new Promise(r=>setTimeout(r,1));
assert.equal(lateClosed,1);assert.equal(painted,prior);late.detachGpu();
const createUrl = URL.createObjectURL;
const revokeUrl = URL.revokeObjectURL;
let createdUrl: string | undefined;
let revokedUrl: string | undefined;
URL.createObjectURL = (object) => (createdUrl = createUrl(object));
URL.revokeObjectURL = (url) => { revokedUrl = url; revokeUrl(url); };
globalThis.Image = class { constructor() { throw Error("no image decoder"); } } as unknown as typeof Image;
current = true;
const rejectedLayers = [{ documentOriginal: { linkId: "rejected-image", hash }, x: 0, y: 0, width: 1, height: 1 }];
const rejected = new JsonLayersCanvasSession(() => JSON.stringify(rejectedLayers), { x: 0, y: 0, zoom: 1 }, () => {}, undefined, undefined, undefined, undefined, undefined, port);
try {
  await rejected.attachCanvas(canvas, 20, 20, 1);
  for (let i = 0; i < 100 && createdUrl === undefined; i++) await new Promise(resolve => setTimeout(resolve, 1));
  assert.ok(createdUrl, "the validated original created an object URL");
  assert.equal(revokedUrl, createdUrl, "image construction failure releases its object URL");
} finally {
  rejected.detachGpu();
  if (createdUrl !== undefined && revokedUrl !== createdUrl) revokeUrl(createdUrl);
  URL.createObjectURL = createUrl;
  URL.revokeObjectURL = revokeUrl;
  globalThis.Image = OldImage;
}
console.log("original request, paint, stale receipt, teardown and rejected image cleanup passed");

const viewportFixture = JSON.parse(readFileSync("🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/🖼️canvas2d-original-viewport/🔣️.json", "utf8"));
globalThis.Image=class {decoding="";src="";naturalWidth=1;naturalHeight=1;complete=true;decode(){return Promise.resolve()}removeAttribute(){this.src=""}} as unknown as typeof Image;
try {
  for (const row of viewportFixture.cases) {
    let requests=0;
    const source={isCurrent:()=>true,open:async()=>{requests++;return {hash,length:bytes.length,read:async(offset:number,length:number)=>bytes.slice(offset,offset+length),cancel(){}}}};
    const records=[{...row.rect,documentOriginal:{linkId:row.name,hash}}];
    const session=new JsonLayersCanvasSession(()=>JSON.stringify(records),row.camera,()=>{},undefined,undefined,undefined,undefined,undefined,source);
    await session.attachCanvas(canvas,viewportFixture.viewport.width,viewportFixture.viewport.height,1);
    await new Promise(resolve=>setTimeout(resolve,2));
    assert.equal(requests>0,row.wanted,row.name);session.detachGpu();
  }
  let requests=0;
  const source={isCurrent:()=>true,open:async()=>{requests++;return {hash,length:bytes.length,read:async(offset:number,length:number)=>bytes.slice(offset,offset+length),cancel(){}}}};
  const records=[{x:30,y:0,width:1,height:1,documentOriginal:{linkId:"pan",hash}}];
  const session=new JsonLayersCanvasSession(()=>JSON.stringify(records),{x:0,y:0,zoom:1},()=>{},undefined,undefined,undefined,undefined,undefined,source);
  await session.attachCanvas(canvas,20,20,1);assert.equal(requests,0);
  session.updateCamera({x:30,y:0,zoom:1});session.renderFrame();
  for(let i=0;i<100 && requests<1;i++)await new Promise(r=>setTimeout(r,1));assert.equal(requests,1);
  await new Promise(r=>setTimeout(r,2));session.updateCamera({x:0,y:0,zoom:1});session.renderFrame();
  session.updateCamera({x:30,y:0,zoom:1});session.renderFrame();
  for(let i=0;i<100 && requests<2;i++)await new Promise(r=>setTimeout(r,1));assert.equal(requests,2);session.detachGpu();
  let pendingRead!:(page:Uint8Array)=>void, cancelled=0, starts=0;
  const delayed={isCurrent:()=>true,open:async()=>{starts++;return {hash,length:bytes.length,read:()=>new Promise<Uint8Array>(resolve=>{pendingRead=resolve}),cancel:()=>{cancelled++}}}};
  const shared=[{x:0,y:0,width:1,height:1,documentOriginal:{linkId:"shared",hash}},{x:30,y:0,width:1,height:1,documentOriginal:{linkId:"shared",hash}}];
  const moving=new JsonLayersCanvasSession(()=>JSON.stringify(shared),{x:0,y:0,zoom:1},()=>{},undefined,undefined,undefined,undefined,undefined,delayed);
  await moving.attachCanvas(canvas,20,20,1);
  for(let i=0;i<100 && !pendingRead;i++)await new Promise(r=>setTimeout(r,1));assert.equal(starts,1);
  moving.updateCamera({x:30,y:0,zoom:1});moving.renderFrame();assert.equal(starts,1);
  moving.updateCamera({x:60,y:0,zoom:1});moving.renderFrame();pendingRead(bytes);
  for(let i=0;i<100 && cancelled===0;i++)await new Promise(r=>setTimeout(r,1));assert.equal(cancelled,1);
  moving.updateCamera({x:0,y:0,zoom:1});moving.renderFrame();
  for(let i=0;i<100 && starts<2;i++)await new Promise(r=>setTimeout(r,1));assert.equal(starts,2);moving.detachGpu();
} finally {globalThis.Image=OldImage;}
console.log("original viewport corpus and pan reentry passed");

let refusedRequests = 0;
const refusingPort = {
  isCurrent: () => true,
  async open() { refusedRequests++; throw Error("original unavailable"); },
};
const refused = new JsonLayersCanvasSession(
  () => JSON.stringify([{ x: 0, y: 0, width: 1, height: 1, documentOriginal: { linkId: "refused-pan", hash } }]),
  { x: 0, y: 0, zoom: 1 }, () => {}, undefined, undefined, undefined, undefined, undefined, refusingPort,
);
try {
  await refused.attachCanvas(canvas, 20, 20, 1);
  await new Promise(resolve => setTimeout(resolve, 0));
  assert.equal(refusedRequests, 1);
  refused.updateCamera({ x: 100, y: 0, zoom: 1 });
  refused.renderFrame();
  refused.updateCamera({ x: 0, y: 0, zoom: 1 });
  refused.renderFrame();
  assert.equal(refusedRequests, 1, "viewport movement does not reopen a refused original");
  refused.syncLayersJson();
  for (let i = 0; i < 100 && refusedRequests < 2; i++) await new Promise(resolve => setTimeout(resolve, 1));
  assert.equal(refusedRequests, 2, "scene sync allows the original to reopen");
} finally {
  refused.detachGpu();
}
console.log("refused original waits for a scene sync across pan reentry");

const { decodeReferenceImageOnPage } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🖼️reference-image-decode/🟦️.ts");
const priorCreateImageBitmap = globalThis.createImageBitmap;
const fallbackUrls = new Set<string>();
const fallbackBlob = new Blob([bytes], { type: "image/png" });
const fallbackInfo = { width: 1, height: 1, orientation: 1, mediaType: "image/png" } as const;
let bitmapClosed = 0;
URL.createObjectURL = (blob) => {
  const url = createUrl(blob);
  fallbackUrls.add(url);
  return url;
};
URL.revokeObjectURL = (url) => {
  fallbackUrls.delete(url);
  revokeUrl(url);
};
try {
  globalThis.Image = class { constructor() { throw Error("no fallback decoder"); } } as unknown as typeof Image;
  await assert.rejects(decodeReferenceImageOnPage(fallbackBlob, fallbackInfo, new AbortController().signal), /no fallback decoder/);
  assert.equal(fallbackUrls.size, 0, "page fallback does not retain URLs after setup failure");

  globalThis.Image = class { decoding = ""; src = ""; async decode() {} } as unknown as typeof Image;
  globalThis.createImageBitmap = (async () => ({ width: 2, height: 1, close() { bitmapClosed++; } })) as unknown as typeof createImageBitmap;
  await assert.rejects(decodeReferenceImageOnPage(fallbackBlob, fallbackInfo, new AbortController().signal), /reference-image-resize/);
  assert.equal(bitmapClosed, 1, "an incorrectly sized browser bitmap is retired");
  assert.equal(fallbackUrls.size, 0);
} finally {
  for (const url of fallbackUrls) revokeUrl(url);
  URL.createObjectURL = createUrl;
  URL.revokeObjectURL = revokeUrl;
  globalThis.Image = OldImage;
  globalThis.createImageBitmap = priorCreateImageBitmap;
}
console.log("shared page decoder releases URLs and refuses incorrectly sized bitmaps");

const oldBitmap = globalThis.createImageBitmap;
const oldCreate = URL.createObjectURL, oldRevoke = URL.revokeObjectURL;
let urls=0, closes=0, mode="success", resolveBitmap!: (value: ImageBitmap)=>void;
URL.createObjectURL = object => { urls++; return oldCreate(object); };
globalThis.Image=class {decoding="";src="";naturalWidth=1;naturalHeight=1;complete=true;decode(){return Promise.resolve()}removeAttribute(){this.src=""}} as unknown as typeof Image;
const bitmap=()=>({width:1,height:1,close(){closes++}} as ImageBitmap);
globalThis.createImageBitmap=(()=>mode==="success" ? Promise.resolve(bitmap()) : mode==="failure" ? Promise.reject(Error("decoder refused")) : mode==="abort" ? Promise.reject(new DOMException("retired","AbortError")) : new Promise<ImageBitmap>(resolve=>{resolveBitmap=resolve})) as typeof createImageBitmap;
try {
  const original=[{x:0,y:0,width:1,height:1,documentOriginal:{linkId:"bitmap",hash}}];
  const source={isCurrent:()=>true,open:async()=>({hash,length:bytes.length,read:async(offset:number,length:number)=>bytes.slice(offset,offset+length),cancel(){}})};
  const make=()=>new JsonLayersCanvasSession(()=>JSON.stringify(original),{x:0,y:0,zoom:1},()=>{},undefined,undefined,undefined,undefined,undefined,source);
  let before=painted;const good=make();await good.attachCanvas(canvas,20,20,1);
  for(let i=0;i<100 && painted===before;i++)await new Promise(r=>setTimeout(r,1));assert.ok(painted>before);assert.equal(urls,0);
  good.updateCamera({x:30,y:0,zoom:1});good.renderFrame();assert.equal(closes,1);
  good.updateCamera({x:0,y:0,zoom:1});good.renderFrame();
  for(let i=0;i<100 && painted<before+2;i++)await new Promise(r=>setTimeout(r,1));good.detachGpu();assert.equal(closes,2);
  mode="failure";before=painted;const fallback=make();await fallback.attachCanvas(canvas,20,20,1);
  for(let i=0;i<100 && painted===before;i++)await new Promise(r=>setTimeout(r,1));assert.ok(painted>before);assert.equal(urls,1);fallback.detachGpu();
  mode="abort";const abort=make();await abort.attachCanvas(canvas,20,20,1);await new Promise(r=>setTimeout(r,2));assert.equal(urls,1);abort.detachGpu();
  mode="pending";const stale=make();await stale.attachCanvas(canvas,20,20,1);
  for(let i=0;i<100 && !resolveBitmap;i++)await new Promise(r=>setTimeout(r,1));stale.updateCamera({x:30,y:0,zoom:1});stale.renderFrame();resolveBitmap(bitmap());
  for(let i=0;i<100 && closes<3;i++)await new Promise(r=>setTimeout(r,1));assert.equal(closes,3);assert.equal(urls,1);stale.detachGpu();
} finally {globalThis.createImageBitmap=oldBitmap;globalThis.Image=OldImage;URL.createObjectURL=oldCreate;URL.revokeObjectURL=oldRevoke;}
console.log("bitmap ownership cases passed");


const { readCanvasOriginal } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/📦️original-port/🟦️.ts");
const altered = bytes.slice();
altered[45] = altered[45]! ^ 1;
let alteredClosed = 0;
const alteredPort = {
  isCurrent: () => true,
  open: async () => ({
    hash, length: altered.length,
    read: async (offset: number, length: number) => altered.slice(offset, offset + length),
    cancel: () => { alteredClosed++; },
  }),
};
await assert.rejects(readCanvasOriginal(alteredPort, { linkId: "altered", hash }, new AbortController().signal), /canvas-original.digest-mismatch/);
assert.equal(alteredClosed, 1);
console.log("original reader rejects a changed body under an accepted receipt");
