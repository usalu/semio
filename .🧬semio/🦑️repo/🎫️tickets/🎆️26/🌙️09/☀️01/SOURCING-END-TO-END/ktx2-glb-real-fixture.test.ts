import { test, expect } from "bun:test";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { DataTexture, RGBAFormat, UnsignedByteType } from "three";
const fixture = await Bun.file(process.cwd()+"/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🧱️ktx2/🧪️tests/🧫️fixtures/ktx2.json").json();

export function makeGlb(texture: Uint8Array): ArrayBuffer {
 const pad=(n:number)=>(n+3)&~3;const vertices=new Float32Array([0,0,0,1,0,0,0,1,0]);const index=new Uint16Array([0,1,2]);const start=pad(vertices.byteLength+index.byteLength);const data=new Uint8Array(pad(start+texture.byteLength));data.set(new Uint8Array(vertices.buffer));data.set(new Uint8Array(index.buffer),vertices.byteLength);data.set(texture,start);
 const json={asset:{version:"2.0"},extensionsUsed:["KHR_texture_basisu"],extensionsRequired:["KHR_texture_basisu"],buffers:[{byteLength:data.length}],bufferViews:[{buffer:0,byteOffset:0,byteLength:vertices.byteLength},{buffer:0,byteOffset:vertices.byteLength,byteLength:index.byteLength},{buffer:0,byteOffset:start,byteLength:texture.length}],accessors:[{bufferView:0,componentType:5126,count:3,type:"VEC3",min:[0,0,0],max:[1,1,0]},{bufferView:1,componentType:5123,count:3,type:"SCALAR"}],images:[{bufferView:2,mimeType:"image/ktx2"}],textures:[{extensions:{KHR_texture_basisu:{source:0}}}],materials:[{pbrMetallicRoughness:{baseColorTexture:{index:0}}}],meshes:[{primitives:[{attributes:{POSITION:0},indices:1,material:0}]}],nodes:[{mesh:0}],scenes:[{nodes:[0]}],scene:0};
 const raw=new TextEncoder().encode(JSON.stringify(json));const n=pad(raw.length);const out=new ArrayBuffer(12+8+n+8+data.length);const view=new DataView(out);view.setUint32(0,0x46546c67,true);view.setUint32(4,2,true);view.setUint32(8,out.byteLength,true);view.setUint32(12,n,true);view.setUint32(16,0x4e4f534a,true);const bytes=new Uint8Array(out);bytes.fill(32,20,20+n);bytes.set(raw,20);view.setUint32(20+n,data.length,true);view.setUint32(24+n,0x004e4942,true);bytes.set(data,28+n);return out;
}

test("Three routes the real embedded KTX2 fixture through the registered Basis loader",async()=>{
 (globalThis as any).self ??= globalThis;const texture=fixture.textures.find(x=>x.name==="etc1s-one-texel")!;const input=Uint8Array.from(Buffer.from(texture.ktx2,"base64"));const expected=texture.levels[0]!;const rgba=Uint8Array.from(Buffer.from(expected.rgba,"base64"));let decoded=0;
 const loader=new GLTFLoader();loader.setKTX2Loader({detectSupport(){return this;},load(url:string,onLoad:(v:DataTexture)=>void,_progress:unknown,onError:(e:unknown)=>void){void fetch(url).then(r=>r.arrayBuffer()).then(bytes=>{expect(Buffer.from(bytes)).toEqual(Buffer.from(input));decoded++;const data=new DataTexture(rgba,expected.width,expected.height,RGBAFormat,UnsignedByteType);data.needsUpdate=true;onLoad(data);},onError);}} as never);
 const result=await loader.parseAsync(makeGlb(input),"");const mesh=result.scene.children[0] as any;expect(decoded).toBe(1);expect(mesh.material.map.image.width).toBe(expected.width);expect(Array.from(mesh.material.map.image.data)).toEqual(Array.from(rgba));
});
