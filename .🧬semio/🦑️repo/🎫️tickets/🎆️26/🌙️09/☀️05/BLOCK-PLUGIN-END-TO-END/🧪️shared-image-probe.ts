import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
const root = process.cwd();
const modulePath = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🟦️.ts";
const fixturePath = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/📥️import/🧪️tests/file-set-texture.json";
const { modelSelectionV1 } = await import(pathToFileURL(`${root}/${modulePath}`).href);
const original = JSON.parse(readFileSync(`${root}/${fixturePath}`, "utf8"));
const doc = structuredClone(original.document), imageUri = doc.images[0].uri;
doc.images = Array.from({length:48}, () => ({uri:imageUri}));
doc.textures = doc.images.map((_,source) => ({source}));
doc.materials = doc.images.map((_,index) => ({pbrMetallicRoughness:{baseColorTexture:{index},metallicFactor:0,roughnessFactor:1}}));
const primitive = doc.meshes[0].primitives[0]; doc.meshes[0].primitives = doc.materials.map((_,material) => ({...primitive,material}));
const files = [new File([JSON.stringify(doc)], "model.gltf"), ...original.resources.map(item => new File([Uint8Array.from(item.bytes)],item.path))];
const limit = files.reduce((total,file)=>total+file.size,0)+2300;
const result = await modelSelectionV1(files,0,limit,{signal:new AbortController().signal,progress(){}});
if ("refusal" in result[0]) { console.log(JSON.stringify({status:"refused",reason:result[0].refusal,limit})); process.exitCode=2; }
else {
 const bytes=new Uint8Array(await result[0].file.arrayBuffer()); const view=new DataView(bytes.buffer); const jsonSize=view.getUint32(12,true); const gltf=JSON.parse(new TextDecoder().decode(bytes.subarray(20,20+jsonSize)).trim());
 const imageSpan=gltf.bufferViews[gltf.images[0].bufferView], binaryStart=20+jsonSize+8;
 const source=Uint8Array.from(original.resources[1].bytes), outputImage=bytes.subarray(binaryStart+imageSpan.byteOffset,binaryStart+imageSpan.byteOffset+imageSpan.byteLength);
 if (gltf.images.length!==48 || new Set(gltf.images.map(image=>image.bufferView)).size!==1 || !source.every((v,i)=>outputImage[i]===v) || outputImage.length!==source.length) throw Error("image mismatch");
 if (gltf.textures.some((entry,i)=>entry.source!==i) || gltf.meshes[0].primitives.some((entry,i)=>entry.material!==i)) throw Error("identity mismatch");
 const validator=(await import("gltf-validator")).default; const report=await validator.validateBytes(bytes,{maxIssues:20}); if(report.issues.numErrors!==0) throw Error(`validator ${JSON.stringify(report.issues)}`);
 const {GLTFLoader}=await import("three/examples/jsm/loaders/GLTFLoader.js"); const {Texture}=await import("three"); const prior=Object.getOwnPropertyDescriptor(globalThis,"self"); Object.defineProperty(globalThis,"self",{value:globalThis,configurable:true});
 let meshes=0;
 try { const loader=new GLTFLoader(); loader.register(parser=>{parser.textureLoader={load:(_url,done)=>done(new Texture())};return {name:"test-texture"}}); const scene=await loader.parseAsync(bytes.buffer,""); scene.scene.traverse(object=>{if(object.isMesh)meshes++}); } finally { if(prior)Object.defineProperty(globalThis,"self",prior); else Reflect.deleteProperty(globalThis,"self"); }
 if(meshes!==48)throw Error(`mesh count ${meshes}`);
 const broken=structuredClone(doc); broken.images[1].mimeType="image/jpeg"; const badFiles=[new File([JSON.stringify(broken)],"model.gltf"),...files.slice(1)]; const bad=await modelSelectionV1(badFiles,0,limit,{signal:new AbortController().signal,progress(){}}); if(!bad[0]?.refusal?.startsWith("semio-refused:malformed"))throw Error(`conflicting media ${JSON.stringify(bad)}`);
 console.log(JSON.stringify({status:"ok",limit,output:bytes.length,images:gltf.images.length,views:1,meshes,validatorErrors:report.issues.numErrors,conflictingMedia:bad[0].refusal}));
}
