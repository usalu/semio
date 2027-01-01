/** 🧪 Runs real type preview with a virtual reflection-safe corner witness. */
import {test,expect} from "bun:test";
import {createHash} from "node:crypto";
import {resolve,dirname} from "node:path";
import {pathToFileURL} from "node:url";
import Ajv from "ajv";
import {Matrix3,Matrix4,Triangle,Vector3} from "three";
import {plugin} from "bun";
import {typeReflectionSource,typePreviewPath} from "./ifc-type-reflection-overlay.ts";
import {readTypeCornerWitness,checkTypeCornerWitnessSteps,stageTypeCornerWitness,reverseTypeTriangleCorners,TYPE_CORNER_LIMIT} from "./ifc-type-corner-witness.ts";
import {parseIfc4x3Step,ifcNumber} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import cases from "./ifc-type-reflection-case.json";
import schema from "./ifc-type-reflection.schema.json";
plugin({name:"type-reflection-test",setup(builder){builder.onLoad({filter:/type-preview[.]ts$/},({path})=>path===typePreviewPath?{contents:typeReflectionSource(),loader:"ts",resolveDir:dirname(path)}:undefined)}});
const {previewIfc4x3Type,resolveIfc4x3TypeRepresentations}=await import(pathToFileURL(typePreviewPath).href) as typeof import("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/type-preview.ts");
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any"),original=await Bun.file(resolve(root,"🧪️fixtures/official",cases.fixture)).text();
const reflected=()=>{const before="#46= IFCSHAPEREPRESENTATION(#2,'Body','Tessellation',(#48));",tail="ENDSEC;\r\n\r\nEND-ISO-10303-21;",added=["#1001= IFCREPRESENTATIONMAP(#45,#1002);","#1002= IFCSHAPEREPRESENTATION(#2,'Body','Tessellation',(#48));","#1003= IFCDIRECTION((0.,-1.,0.));","#1004= IFCCARTESIANTRANSFORMATIONOPERATOR3D($,#1003,#47,1.,$);","#1005= IFCMAPPEDITEM(#1001,#1004);"].join("\r\n");if(original.split(before).length!==2||original.split(tail).length!==2)throw Error("fixture");return original.replace(before,"#46= IFCSHAPEREPRESENTATION(#2,'Body','MappedRepresentation',(#1005));").replace(tail,added+"\r\n"+tail)};
const drain=<T>(g:Generator<void,T,void>)=>{for(;;){const result=g.next();if(result.done)return result.value}};
test("reflected type corrects indices and normals and records authored corner occurrence",async()=>{
 expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);expect(createHash("sha256").update(original).digest("hex")).toBe(cases.source);expect(TYPE_CORNER_LIMIT).toBe(cases.witnessCornerLimit);
 const baseSnapshot=await parseIfc4x3Step(original),changedSnapshot=await parseIfc4x3Step(reflected()),baseResult=await previewIfc4x3Type(baseSnapshot,BigInt(cases.type)),result=await previewIfc4x3Type(changedSnapshot,BigInt(cases.type)),base=baseResult.artifact?.find(m=>m.entityId===BigInt(cases.item))!,mesh=result.artifact?.find(m=>m.entityId===BigInt(cases.item))!;
 expect(base).toBeDefined();expect(mesh).toBeDefined();expect(mesh.indices).toHaveLength(cases.triangles*3);expect(mesh.normalIndices).toHaveLength(cases.triangles*3);
 const leaf=(await resolveIfc4x3TypeRepresentations(changedSnapshot,BigInt(cases.type))).artifact?.find(x=>x.entityId===BigInt(cases.item))!;expect(new Matrix4().fromArray(leaf.frame).determinant()).toBeLessThan(0);
 const owner={typeId:BigInt(cases.type),mapId:BigInt(cases.map),itemId:BigInt(cases.item)},proof=readTypeCornerWitness(mesh)!;expect(proof).toBeDefined();expect<number[]>([...proof.permutation]).toEqual(cases.reflected);expect(drain(checkTypeCornerWitnessSteps(mesh,owner))).toBe(true);expect(Object.isFrozen(proof)).toBe(true);expect(Object.isFrozen(proof.sourceIndices)).toBe(true);
 const bproof=readTypeCornerWitness(base)!;expect<number[]>([...bproof.permutation]).toEqual(cases.identity);expect(drain(checkTypeCornerWitnessSteps(base,owner))).toBe(true);
 const graph=new Map(baseSnapshot.entities.map(e=>[e.id,e])),textureMap=graph.get(BigInt(cases.uvMap))!,uvEntity=graph.get(BigInt(cases.textureVertices))!,uvRows=(uvEntity.args[0] as any).value.map((row:any)=>row.value.map(ifcNumber)),texIndices=(textureMap.args[3] as any).value.flatMap((row:any)=>row.value.map((x:any)=>Number(x.value)-1)),normalMatrix=new Matrix3().getNormalMatrix(new Matrix4().makeScale(1,-1,1));
 const alignedUV=mesh.indices.map((_,i)=>uvRows[texIndices[Math.floor(i/3)*3+proof.permutation[i%3]!]!]);expect(alignedUV.slice(0,3)).toEqual([[0.5,0.5],[1,0.5],[0.961939766255643,0.308658283817455]]);
 for(let i=0;i<mesh.indices.length;i++){
  const sourceOffset=Math.floor(i/3)*3+cases.reflected[i%3]!;
  expect(mesh.indices[i]).toBe(base.indices[sourceOffset]);expect(mesh.normalIndices![i]).toBe(base.normalIndices![sourceOffset]);expect(proof.sourceIndices[sourceOffset]).toBe(base.indices[sourceOffset]);expect(proof.sourceNormalIndices![sourceOffset]).toBe(base.normalIndices![sourceOffset]);
  expect(alignedUV[i]).toEqual(uvRows[texIndices[sourceOffset]!]!);const expectedPoint=new Vector3(...base.positions[base.indices[sourceOffset]!]!).applyMatrix4(new Matrix4().makeScale(1,-1,1));expect(expectedPoint.distanceTo(new Vector3(...mesh.positions[mesh.indices[i]!]!))).toBeLessThan(1e-12);
  const n=new Vector3(...base.normals![base.normalIndices![sourceOffset]!]!).applyMatrix3(normalMatrix).normalize();expect(n.distanceTo(new Vector3(...mesh.normals![mesh.normalIndices![i]!]!))).toBeLessThan(1e-12);
 }
 for(let i=0;i<mesh.indices.length;i+=3){const p=mesh.indices.slice(i,i+3).map(index=>new Vector3(...mesh.positions[index]!)),normal=new Triangle(p[0],p[1],p[2]).getNormal(new Vector3());for(let j=0;j<3;j++)expect(normal.dot(new Vector3(...mesh.normals![mesh.normalIndices![i+j]!]!))).toBeGreaterThan(0)}
 const prior=mesh.indices[0]!;mesh.indices[0]=mesh.indices[1]!;expect(drain(checkTypeCornerWitnessSteps(mesh,owner))).toBe(false);mesh.indices[0]=prior;
 const n=mesh.normalIndices![0]!;mesh.normalIndices![0]=mesh.normalIndices![1]!;expect(drain(checkTypeCornerWitnessSteps(mesh,owner))).toBe(false);mesh.normalIndices![0]=n;
 expect(drain(checkTypeCornerWitnessSteps(mesh,{...owner,mapId:999n}))).toBe(false);expect(readTypeCornerWitness({...mesh})).toBeUndefined();
});
test("cancellation during reversal or witness staging publishes no result",async()=>{
 const snapshot=await parseIfc4x3Step(reflected());
 for(const phase of ["type-triangle-corners","type-triangulation-orientation"]){const c=new AbortController();let saw=false;await expect(previewIfc4x3Type(snapshot,BigInt(cases.type),{signal:c.signal,batchSize:1,progress(p){if(p.phase===phase&&p.completed>2){saw=true;c.abort()}}})).rejects.toThrow();expect(saw).toBe(true)}
});

test("witness memory limit refuses extra copies but reversal still completes",()=>{
 const count=TYPE_CORNER_LIMIT+3,mesh={indices:Array.from({length:count},(_,i)=>i),normalIndices:Array.from({length:count},(_,i)=>i)},owner={typeId:1n,mapId:2n,itemId:3n};
 expect(drain(stageTypeCornerWitness(mesh,owner,true))).toBeUndefined();drain(reverseTypeTriangleCorners(mesh));expect(mesh.indices.slice(0,3)).toEqual([0,2,1]);expect(mesh.normalIndices.slice(0,3)).toEqual([0,2,1]);expect(readTypeCornerWitness(mesh)).toBeUndefined();
});

test("PnIndex keeps distinct coordinate and normal source occurrences under reflection",async()=>{
 const {makeIfcTexturePreviewFixture}=await import("./ifc-texture-preview-fixture.ts"),{ifcReal}=await import("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts"),snapshot=await parseIfc4x3Step((await makeIfcTexturePreviewFixture()).toString());
 const ref=(value:bigint)=>({kind:"reference" as const,value}),unset={kind:"unset" as const},agg=(value:any[])=>({kind:"aggregate" as const,value}),integer=(value:number)=>({kind:"integer" as const,value:BigInt(value)}),text=(value:string)=>({kind:"string" as const,value});
 const get=(id:bigint)=>snapshot.entities.find(e=>e.id===id)!,face=get(48n),shape=get(46n);
 face.args[1]=agg(Array.from({length:4},()=>agg([ifcReal(0),ifcReal(0),ifcReal(1)])));face.args[3]=agg([[3,2,1],[3,1,4]].map(row=>agg(row.map(integer))));face.args[4]=agg([3,2,1,4].map(integer));
 shape.args[2]=text("MappedRepresentation");shape.args[3]=agg([ref(1005n)]);
 snapshot.entities.push({id:1001n,name:"IFCREPRESENTATIONMAP",args:[ref(45n),ref(1002n)]},{id:1002n,name:"IFCSHAPEREPRESENTATION",args:[ref(2n),text("Body"),text("Tessellation"),agg([ref(48n)])]},{id:1003n,name:"IFCDIRECTION",args:[agg([ifcReal(0),ifcReal(-1),ifcReal(0)])]},{id:1004n,name:"IFCCARTESIANTRANSFORMATIONOPERATOR3D",args:[unset,ref(1003n),ref(47n),ifcReal(1),unset]},{id:1005n,name:"IFCMAPPEDITEM",args:[ref(1001n),ref(1004n)]});
 const result=await previewIfc4x3Type(snapshot,43n),mesh=result.artifact?.find(m=>m.entityId===48n)!;expect(mesh).toBeDefined();expect(mesh.indices).toEqual([0,2,1,0,3,2]);expect(mesh.normalIndices).toEqual([2,0,1,2,3,0]);const proof=readTypeCornerWitness(mesh)!;expect(proof.sourceIndices).toEqual([0,1,2,0,2,3]);expect(proof.sourceNormalIndices).toEqual([2,1,0,2,0,3]);expect(proof.permutation).toEqual([0,2,1]);expect(drain(checkTypeCornerWitnessSteps(mesh,{typeId:43n,mapId:44n,itemId:48n}))).toBe(true);
 for(let i=0;i<mesh.indices.length;i+=3){const p=mesh.indices.slice(i,i+3).map(index=>new Vector3(...mesh.positions[index]!)),n=new Triangle(p[0],p[1],p[2]).getNormal(new Vector3());for(let j=0;j<3;j++)expect(n.dot(new Vector3(...mesh.normals![mesh.normalIndices![i+j]!]!))).toBeGreaterThan(0)}
});
