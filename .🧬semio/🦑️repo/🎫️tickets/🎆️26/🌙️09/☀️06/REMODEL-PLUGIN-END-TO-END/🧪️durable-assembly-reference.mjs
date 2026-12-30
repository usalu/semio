import fs from 'node:fs/promises';
import path from 'node:path';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
const ticket=path.dirname(fileURLToPath(import.meta.url)), repo=ticket.slice(0,ticket.indexOf('/.🧬semio/')), require=createRequire(path.join(repo,'package.json'));
const root=path.join(repo,'✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any'), dir=path.join(root,'🧬️schema/🧩️component-assembly');
const json=async p=>JSON.parse(await fs.readFile(p,'utf8'));
const schema=await json(path.join(dir,'🔣️.json')), assembly=await json(path.join(dir,'🧪️tests/🔗️durable.json'));
const fixture=await json(path.join(root,'🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🧱️content/🔣️.json'));
const Ajv=require('ajv/dist/2020').default, validate=new Ajv({strict:false}).compile(schema);
if(!validate(assembly)) throw Error(JSON.stringify(validate.errors));
const number=x=>{const b=Buffer.alloc(8);b.writeBigUInt64BE(BigInt('0x'+x.bits));return b.readDoubleBE()};
const semantic=(value, content)=>{
 const ids=new Set(), placements=new Set();
 for(const c of value.components){if(ids.has(c.id))return false;ids.add(c.id);const r=content.reference,h=c.mesh;if(h.childId!==r.childId||h.target.artifactId!==r.artifactId||h.target.dialect.artifactKind!==r.artifactKind||h.target.dialect.standard!==r.standard||h.target.dialect.subset!==r.subset||Number(h.target.artifactId.split(':').at(-1))!==content.chunks.length)return false;}
 for(const p of value.instances){if(placements.has(p.id)||!ids.has(p.componentId)||![...p.translation,...p.rotationWxyz,...p.scale].map(number).every(Number.isFinite)||p.scale.map(number).some(x=>x===0)||Math.abs(p.rotationWxyz.map(number).reduce((s,n)=>s+n*n,0)-1)>1e-6)return false;placements.add(p.id)}return true;
};
if(!semantic(assembly,fixture.mesh))throw Error('valid reference rejected');
for(const change of [x=>x.components.push(structuredClone(x.components[0])),x=>x.instances.push(structuredClone(x.instances[0])),x=>x.instances[0].componentId='missing',x=>x.components[0].mesh.target.artifactId='remodeling-mesh-content:11',x=>x.instances[0].rotationWxyz=Array(4).fill({bits:'0000000000000000'}),x=>x.instances[0].scale[0]={bits:'0000000000000000'},x=>x.instances[0].translation[0]={bits:'7ff0000000000000'}]){let bad=structuredClone(assembly);change(bad);if(semantic(bad,fixture.mesh))throw Error('invalid reference accepted')}
const {NodeIO}=require('@gltf-transform/core');
const positions=fixture.mesh.chunks.find(x=>x.field==='positions').values,indices=fixture.mesh.chunks.find(x=>x.field==='indices').values;
const binary=Buffer.alloc(positions.length*4+indices.length*2);positions.forEach((v,i)=>binary.writeFloatLE(v,i*4));indices.forEach((v,i)=>binary.writeUInt16LE(v,positions.length*4+i*2));
const length=(binary.length+3)&~3, bin=Buffer.alloc(length);binary.copy(bin);
const model={asset:{version:'2.0'},scene:0,scenes:[{nodes:[0,1]}],nodes:assembly.instances.map(p=>({name:p.id,mesh:0,translation:p.translation.map(number),rotation:[...p.rotationWxyz.slice(1).map(number),number(p.rotationWxyz[0])],scale:p.scale.map(number)})),meshes:[{name:'triangle',primitives:[{attributes:{POSITION:0},indices:1}]}],buffers:[{byteLength:length}],bufferViews:[{buffer:0,byteOffset:0,byteLength:positions.length*4},{buffer:0,byteOffset:positions.length*4,byteLength:indices.length*2}],accessors:[{bufferView:0,componentType:5126,count:3,type:'VEC3',min:[0,0,0],max:[1,1,0]},{bufferView:1,componentType:5123,count:3,type:'SCALAR'}]};
let jsonBytes=Buffer.from(JSON.stringify(model)), padded=Buffer.alloc((jsonBytes.length+3)&~3,0x20);jsonBytes.copy(padded);let bytes=Buffer.alloc(12+8+padded.length+8+bin.length);bytes.writeUInt32LE(0x46546c67,0);bytes.writeUInt32LE(2,4);bytes.writeUInt32LE(bytes.length,8);bytes.writeUInt32LE(padded.length,12);bytes.writeUInt32LE(0x4e4f534a,16);padded.copy(bytes,20);let off=20+padded.length;bytes.writeUInt32LE(bin.length,off);bytes.writeUInt32LE(0x004e4942,off+4);bin.copy(bytes,off+8);
const roundtrip=await new NodeIO().readBinary(bytes),nodes=roundtrip.getRoot().listNodes();
if(nodes.length!==2||nodes[0].getMesh()!==nodes[1].getMesh()||roundtrip.getRoot().listMeshes().length!==1||nodes[1].getTranslation()[0]!==2)throw Error('shared mesh roundtrip');
console.log('real durable handle and two occurrences match the independent glTF readback');
