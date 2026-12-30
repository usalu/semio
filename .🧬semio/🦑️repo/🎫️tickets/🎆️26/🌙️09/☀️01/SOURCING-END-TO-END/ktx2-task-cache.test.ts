import {test,expect} from "bun:test";
import {KTX2Loader} from "three/examples/jsm/loaders/KTX2Loader.js";
import {GLTFLoader} from "three/examples/jsm/loaders/GLTFLoader.js";
import {Cache} from "three";
import {prepared,decoderControl} from "./ktx2-parser-staged.test.ts";
import {makeGlb} from "./ktx2-glb-real-fixture.test.ts";
const fixture=await Bun.file(process.cwd()+"/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🧱️ktx2/🧪️tests/🧫️fixtures/ktx2.json").json();const raw=Uint8Array.from(Buffer.from(fixture.textures.find((x:any)=>x.name==="etc1s-one-texel").ktx2,"base64"));
const counts=new Map<any,number>();function realLoader(owner:any){const decoder:any=new KTX2Loader();decoder.workerConfig={};decoder.init=async()=>decoder;decoder.workerPool.postMessage=async()=>{counts.set(owner,(counts.get(owner)??0)+1);return {data:{owner}};};decoder._createTextureFrom=(data:any)=>({owner:data.owner});decoder.dispose=()=>{};return decoder;}
const parse=(decoder:any,bytes:ArrayBuffer)=>new Promise<any>((resolve,reject)=>decoder.parse(bytes,resolve,reject));const load=(decoder:any,url:string)=>new Promise<any>((resolve,reject)=>decoder.load(url,resolve,undefined,reject));

test("Three global KTX2 task cache aliases one buffer across different loaders",async()=>{counts.clear();const a={},b={},bytes=raw.slice().buffer,first=realLoader(a),second=realLoader(b);const [one,two]=await Promise.all([parse(first,bytes),parse(second,bytes)]);expect(one.owner).toBe(a);expect(two).toBe(one);expect(counts.get(a)).toBe(1);expect(counts.get(b)??0).toBe(0);});

test("the staged per-parse copy isolates renderer tasks even for a shared external FileLoader buffer",async()=>{
 counts.clear();const a={},b={};decoderControl.factory=realLoader;const glb=makeGlb(raw),la=new GLTFLoader(),lb=new GLTFLoader();try{const finishA=await prepared.prepareGltfPreviewDecodersV1(la,glb,undefined,a),finishB=await prepared.prepareGltfPreviewDecodersV1(lb,glb,undefined,b);const shared=raw.slice().buffer;const [one,two]=await Promise.all([parse(la.ktx2Loader,shared),parse(lb.ktx2Loader,shared)]);expect(one.owner).toBe(a);expect(two.owner).toBe(b);expect(one).not.toBe(two);expect(shared.byteLength).toBe(raw.length);
 const cached=raw.slice().buffer,url="https://example.test/shared.ktx2",old=Cache.enabled;Cache.enabled=true;Cache.add("file:"+url,cached);try{const [externalA,externalB]=await Promise.all([load(la.ktx2Loader,url),load(lb.ktx2Loader,url)]);expect(externalA.owner).toBe(a);expect(externalB.owner).toBe(b);expect(externalA).not.toBe(externalB);expect(cached.byteLength).toBe(raw.length);}finally{Cache.remove("file:"+url);Cache.enabled=old;}
 expect(counts.get(a)).toBe(2);expect(counts.get(b)).toBe(2);await Promise.all([finishA(),finishB()]);}finally{decoderControl.factory=undefined;}
});
