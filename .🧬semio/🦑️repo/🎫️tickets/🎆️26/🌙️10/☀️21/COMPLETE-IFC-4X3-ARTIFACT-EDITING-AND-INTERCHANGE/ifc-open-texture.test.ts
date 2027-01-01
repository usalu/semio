/** 🧪 Checks source-authored open winding against WebIFC indices and independent triangle normals. */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {Triangle,Vector3} from "three";
import {createRequire} from "node:module";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {assertWebIfcIntegrityV1} from "./native-source-webifc-integrity.ts";
import lock from "./ifc-webifc-oracle-lock.json";
import vector from "./ifc-open-texture-case.json";
import schema from "./ifc-open-texture-case.schema.json";
import {makeOpenTextureFixture} from "./ifc-open-texture-fixture.ts";
import {certifyIfcOpenWinding} from "./ifc-convex-outward.ts";
import {parseIfc4x3Step} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import {previewIfc4x3Type} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/type-preview.ts";

import {provePositiveTypeTexture} from "./ifc-positive-preview-proof.ts";
import {positiveFrameClassifier} from "./ifc-positive-frame-classifier.ts";
import {previewProjection} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/render.ts";

async function mesh(source:string){
 const result=await previewIfc4x3Type(await parseIfc4x3Step(source),43n);
 const row=result.artifact?.find(x=>x.entityId===48n);
 if(!row)throw Error("Missing represented texture fixture");
 return row;
}
const cert=async(source:string)=>certifyIfcOpenWinding(source,48n,await mesh(source));

test("an explicitly open folded plate has independently verified positive face winding",async()=>{
 expect(new Ajv({strict:true}).validate(schema,vector)).toBe(true);
 const source=await makeOpenTextureFixture(),represented=await mesh(source);
 expect(await cert(source)).toEqual({admitted:true,triangles:4,boundaryEdges:6});
 const packageDir=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");
 for(const name of Object.keys(lock.files))assertWebIfcIntegrityV1(name,await readFile(resolve(packageDir,name)));
 const {IfcAPI}=createRequire(resolve(packageDir,"package.json"))(resolve(packageDir,"web-ifc-api-node.js"));
 const api=new IfcAPI();await api.Init();const id=api.OpenModel(new TextEncoder().encode(source));
 try{
  const face=api.GetRawLineData(id,48).arguments;
  expect(face[2].value).toBe(false);
  expect(face[3].map((row:{value:number}[])=>row.map(n=>n.value))).toEqual(vector.faces);
 }finally{api.CloseModel(id);api.Dispose();}
 const normals=[];
 for(let i=0;i<represented.indices.length;i+=3){
  const vertices=represented.indices.slice(i,i+3).map(index=>new Vector3(...represented.positions[index]!));
  normals.push(new Triangle(vertices[0],vertices[1],vertices[2]).getNormal(new Vector3()).toArray());
 }
 expect(normals.map(row=>row.map(n=>n===0?0:n))).toEqual(vector.outward);
});

test("folded orientation is accepted, false closure and repeated edge direction are refused",async()=>{
 const source=await makeOpenTextureFixture(),flag=source.replace("#48=IFCTRIANGULATEDFACESET(#49,$,.F.","#48=IFCTRIANGULATEDFACESET(#49,$,.T.");
 expect(await cert(flag)).toEqual({admitted:false,reason:"source"});
 const flipped=source.replace("(1,2,3),(1,3,4),(4,3,6),(4,6,5)","(1,2,3),(1,4,3),(4,3,6),(4,6,5)");
 expect(await cert(flipped)).toEqual({admitted:false,reason:"edge"});
 const points=await mesh(source);points.positions[4]![0]+=0.125;
 expect(await certifyIfcOpenWinding(source,48n,points)).toEqual({admitted:false,reason:"represented"});
});


test("the actual type preview classifies both folded texture orientations in one frame",async()=>{
 const source=await makeOpenTextureFixture(),represented=await mesh(source);
 const witness=await provePositiveTypeTexture(source,represented,{signal:new AbortController().signal,isCurrent:()=>true});
 expect(witness?.textureMapId).toBe(51n);
 const frame={width:400,height:300,view:{center:[0,0,0] as [number,number,number],radius:3},camera:{yaw:0,pitch:0.6,zoom:1,panX:0,panY:0}};
 const classify=positiveFrameClassifier(witness!,represented,51n,57n,frame,()=>true)!;
 const {project}=previewProjection(frame),sides=[];
 for(let i=0;i<represented.indices.length;i+=3){
  const at=(corner:number)=>project(represented.positions[represented.indices[i+corner]!]!);
  sides.push(classify(i,[at(0),at(1),at(2)]));
 }
 expect(sides).toEqual(["positive","positive","negative","negative"]);
});
