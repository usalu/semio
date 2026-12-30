import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {parse} from "jsonc-parser";
const input=await readFile("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/📸️snapshot/🧳️snapshot-root/root-catalogue.json","utf8");
const fixture=JSON.parse(input);assert.deepEqual(parse(input),fixture);
const fields={
 document:["asset","scenes","nodes","meshes","accessors","bufferViews","buffers","materials","textures","images","samplers","skins","animations","cameras"],
 asset:[],scene:[],node:[],mesh:["primitives"],primitive:[],accessor:[],bufferView:[],buffer:[],
 material:["pbrMetallicRoughness","normalTexture","occlusionTexture","emissiveTexture"],
 pbrMetallicRoughness:["baseColorTexture","metallicRoughnessTexture"],baseColorTexture:[],metallicRoughnessTexture:[],normalTexture:[],occlusionTexture:[],emissiveTexture:[],
 texture:[],image:[],sampler:[],skin:[],animation:["channels","samplers"],channel:["target"],target:[],animationSampler:[],camera:["perspective","orthographic"],perspective:[],orthographic:[]
};
const types={scenes:"scene",nodes:"node",meshes:"mesh",primitives:"primitive",accessors:"accessor",bufferViews:"bufferView",buffers:"buffer",materials:"material",textures:"texture",images:"image",samplers:"sampler",skins:"skin",animations:"animation",channels:"channel",cameras:"camera"};
function visit(value,type,path){
 const out=[];
 for(const field of fields[type]){
  const item=value[field];if(item===undefined||item===null)continue;
  const child=type==="animation"&&field==="samplers"?"animationSampler":types[field]??field;
  if(Array.isArray(item)){for(let i=0;i<item.length;i++)out.push(...visit(item[i],child,path+field+"/"+i+"/"));}
  else out.push(...visit(item,child,path+field+"/"));
 }
 for(const field of ["extensions","extras"])if(Object.hasOwn(value,field))out.push(path+field);
 return out;
}
const actual=visit(fixture.document,"document","");
assert.deepEqual(actual,fixture.expected);
assert.equal(actual.length,12);
assert.equal(fixture.document.asset.extras,null);
assert.equal(fixture.document.meshes[0].primitives[1].extensions,null);
assert.equal(fixture.document.extras,null);
console.log("JSON.parse and jsonc-parser agree: 12 ordered roots, repeated owners and three explicit nulls.");

const base="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any";
const law=JSON.parse(await readFile(base+"/🚪️io/💾️binary/📸️snapshot/📦️pack/borrowed-json-roots.json","utf8"));
const kinds=["Document","Accessor","Animation","Channel","Target","AnimationSampler","Asset","BufferView","Buffer","Camera","Orthographic","Perspective","Image","Material","Emissive","Normal","Occlusion","Pbr","BaseColor","MetallicRoughness","Mesh","Primitive","Node","Sampler","Scene","Skin","Texture"];
assert.equal(law.paths.length,kinds.length);assert.equal(new Set(kinds).size,kinds.length);
const rust=await readFile(base+"/🧬️schema/📸️snapshot/🧳️snapshot-root/root-catalogue.rs","utf8");
for(const kind of kinds)assert.ok(rust.includes("JsonRootOwner::"+kind+"=>"),kind);
console.log("Found 27 typed root arms and 27 law locations; this static count does not prove traversal reachability.");
