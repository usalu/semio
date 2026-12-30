import {createRequire} from "node:module";
import {readFile, mkdir, writeFile} from "node:fs/promises";
import {dirname, join, resolve} from "node:path";
import {fileURLToPath} from "node:url";
import assert from "node:assert/strict";

const here=dirname(fileURLToPath(import.meta.url)), require=createRequire(resolve(process.cwd(),"package.json"));
const draco=require("draco3d"), fixture=JSON.parse(await readFile(join(here,"draco-mesh-fixture.json"),"utf8"));
const [enc,dec]=await Promise.all([draco.createEncoderModule({}),draco.createDecoderModule({})]);
const mesh=new enc.Mesh(),builder=new enc.MeshBuilder(),encoder=new enc.Encoder(),out=new enc.DracoInt8Array();
const created=[];
try {
 builder.AddFacesToMesh(mesh,fixture.triangles,new Uint32Array(fixture.indices));
 for(const a of fixture.attributes){
  const id=a.kind==="F32"?builder.AddFloatAttribute(mesh,enc.POSITION,fixture.points,a.components,new Float32Array(a.values)):builder.AddUInt8Attribute(mesh,enc.COLOR,fixture.points,a.components,new Uint8Array(a.values));
  assert.ok(id>=0);created.push(id);
 }
 encoder.SetEncodingMethod(enc.MESH_SEQUENTIAL_ENCODING);encoder.SetSpeedOptions(5,5);
 const size=encoder.EncodeMeshToDracoBuffer(mesh,out);assert.ok(size>0);
 const bytes=Uint8Array.from({length:size},(_,i)=>out.GetValue(i)&255);
 const decoder=new dec.Decoder(),decoded=new dec.Mesh(),status=decoder.DecodeArrayToMesh(bytes,bytes.length,decoded);
 try {
  assert.equal(status.ok(),true);assert.equal(decoded.num_points(),fixture.points);assert.equal(decoded.num_faces(),fixture.triangles);
  const values=[],ids={};
  for(let i=0;i<fixture.attributes.length;i++){
   const expected=fixture.attributes[i],attribute=decoder.GetAttribute(decoded,created[i]);
   assert.ok(attribute.ptr);ids[expected.semantic]=attribute.unique_id();assert.equal(attribute.unique_id(),expected.uniqueId);const byId=decoder.GetAttributeByUniqueId(decoded,expected.uniqueId);assert.ok(byId?.ptr);assert.equal(byId.unique_id(),expected.uniqueId);assert.equal(attribute.num_components(),expected.components);assert.equal(attribute.data_type(),expected.kind==="F32"?dec.DT_FLOAT32:dec.DT_UINT8);
   const array=expected.kind==="F32"?new dec.DracoFloat32Array():new dec.DracoUInt8Array();
   try{const ok=expected.kind==="F32"?decoder.GetAttributeFloatForAllPoints(decoded,attribute,array):decoder.GetAttributeUInt8ForAllPoints(decoded,attribute,array);assert.equal(ok,true);const result=Array.from({length:array.size()},(_,j)=>array.GetValue(j));assert.deepEqual(result,expected.values);const packed=Buffer.alloc(result.length*(expected.kind==="F32"?4:1));result.forEach((value,j)=>expected.kind==="F32"?packed.writeFloatLE(value,j*4):packed.writeUInt8(value,j));values.push({semantic:expected.semantic,uniqueId:attribute.unique_id(),kind:expected.kind,dataType:attribute.data_type(),components:attribute.num_components(),values:result,littleEndianHex:packed.toString("hex")});}finally{dec.destroy(array);}
  }
  const indices=[],face=new dec.DracoInt32Array();try{for(let i=0;i<decoded.num_faces();i++){assert.equal(decoder.GetFaceFromMesh(decoded,i,face),true);for(let j=0;j<3;j++)indices.push(face.GetValue(j));}}finally{dec.destroy(face);}
  assert.deepEqual(indices,fixture.indices);assert.ok(indices.every(index=>index>=0&&index<decoded.num_points()));
  const payloadBytes=indices.length*4+values.reduce((n,a)=>n+a.values.length*(a.dataType===dec.DT_FLOAT32?4:1),0);assert.equal(payloadBytes,84);
  for(const row of fixture.limits)assert.equal(decoded.num_points()<=row.points&&decoded.num_faces()<=row.triangles&&payloadBytes<=row.bytes?"ok":"too-large",row.expected,row.name);
  const missing=decoder.GetAttributeByUniqueId(decoded,999999);assert.ok(!missing||!missing.ptr);
  const cloud=new enc.PointCloud(),cloudBuilder=new enc.PointCloudBuilder(),cloudOut=new enc.DracoInt8Array();
  let cloudBytes;try{cloudBuilder.AddFloatAttribute(cloud,enc.POSITION,fixture.points,3,new Float32Array(fixture.attributes[0].values));const count=encoder.EncodePointCloudToDracoBuffer(cloud,false,cloudOut);assert.ok(count>0);cloudBytes=Uint8Array.from({length:count},(_,i)=>cloudOut.GetValue(i)&255);}finally{enc.destroy(cloudOut);enc.destroy(cloudBuilder);enc.destroy(cloud);}
  const invalidCases={truncated:bytes.slice(0,Math.floor(bytes.length/2)),"invalid-header":Uint8Array.from(bytes,(_,i)=>i<5?0:bytes[i]),"point-cloud":cloudBytes};
  for(const [name,input] of Object.entries(invalidCases)){const bad=new dec.Mesh(),verdict=decoder.DecodeArrayToMesh(input,input.length,bad);try{assert.equal(verdict.ok(),false,name);}finally{dec.destroy(verdict);dec.destroy(bad);}}
  const folder=join(here,"🗑️generated");await mkdir(folder,{recursive:true});await writeFile(join(folder,"draco-quad.drc"),bytes);for(const [name,input] of Object.entries(invalidCases))await writeFile(join(folder,`draco-${name}.drc`),input);await writeFile(join(folder,"draco-quad-observed.json"),JSON.stringify({name:fixture.name,compressedBytes:bytes.length,payloadBytes,points:decoded.num_points(),triangles:decoded.num_faces(),indices,ids,attributes:values},null,2)+"\n");
  console.log(JSON.stringify({points:decoded.num_points(),triangles:decoded.num_faces(),compressedBytes:bytes.length,payloadBytes,ids,limits:fixture.limits.length,invalid:Object.keys(invalidCases)}));
 } finally {dec.destroy(status);dec.destroy(decoded);dec.destroy(decoder);}
} finally {enc.destroy(out);enc.destroy(encoder);enc.destroy(builder);enc.destroy(mesh);}
