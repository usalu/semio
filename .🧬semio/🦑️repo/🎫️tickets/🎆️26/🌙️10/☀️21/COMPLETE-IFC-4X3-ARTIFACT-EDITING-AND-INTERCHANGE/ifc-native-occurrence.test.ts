/** 🧪 Exercises the actual bounded mapping cursor and reflected type preview in memory. */
import {test,expect} from "bun:test";
import {plugin} from "bun";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {Matrix4} from "three";
import {mappingPath,occurrenceMappingSource,occurrenceGeometrySource} from "./ifc-native-occurrence-overlay.ts";
import {typePreviewPath,typeReflectionSource} from "./ifc-type-reflection-overlay.ts";
import {proveNormalFrameSteps,normalFrameCurrentSteps} from "./ifc-native-normal.ts";
const rootGeometry=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry.ts");
plugin({name:"native-occurrence-virtual",setup(b){b.onLoad({filter:/geometry[.]ts$/},({path})=>path===rootGeometry?{contents:occurrenceGeometrySource(),loader:"ts",resolveDir:dirname(path)}:undefined);b.onLoad({filter:/mapping[.]ts$/},({path})=>path===mappingPath?{contents:occurrenceMappingSource(),loader:"ts",resolveDir:dirname(path)}:undefined);b.onLoad({filter:/type-preview[.]ts$/},({path})=>path===typePreviewPath?{contents:typeReflectionSource(),loader:"ts",resolveDir:dirname(path)}:undefined)}});
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const {parseIfc4x3Step,ifcReal,ifcNumber}=await import(root+"/🚪️io/step.ts"),{IfcGeometryGraph,ifcIdentity,inspectTicketNativeOccurrence}=await import(root+"/🚪️io/geometry.ts") as any,{IfcRepresentationCursor}=await import(pathToFileURL(mappingPath).href),{previewIfc4x3Type}=await import(pathToFileURL(typePreviewPath).href);
const original=await Bun.file(resolve(root,"🧪️fixtures/official/tessellation-with-pixel-texture.ifc")).text();
const modified=()=>{const before="#46= IFCSHAPEREPRESENTATION(#2,'Body','Tessellation',(#48));",tail="ENDSEC;\r\n\r\nEND-ISO-10303-21;",added=["#1001= IFCREPRESENTATIONMAP(#45,#1002);","#1002= IFCSHAPEREPRESENTATION(#2,'Body','Tessellation',(#48));","#1003= IFCDIRECTION((0.,-1.,0.));","#1004= IFCCARTESIANTRANSFORMATIONOPERATOR3D($,#1003,#47,1.,$);","#1005= IFCMAPPEDITEM(#1001,#1004);"].join("\r\n");if(original.split(before).length!==2||original.split(tail).length!==2)throw Error("fixture");return original.replace(before,"#46= IFCSHAPEREPRESENTATION(#2,'Body','MappedRepresentation',(#1005));").replace(tail,added+"\r\n"+tail)};
const drain=<T>(g:Generator<void,T,void>)=>{for(;;){const r=g.next();if(r.done)return r.value}};
test("real mapped cursor preserves repeated exact occurrence paths from its private graph",async()=>{
 const snapshot=await parseIfc4x3Step(modified()),graph=(await IfcGeometryGraph.capture(snapshot)).artifact!,ref={kind:"reference" as const,value:1005n};
 const cursor=new IfcRepresentationCursor(graph,[ref,ref],ifcIdentity(),20,500),a=drain<any>(cursor.nextSteps())!,b=drain<any>(cursor.nextSteps())!;
 expect(a.item.id).toBe(48n);expect(b.item.id).toBe(48n);expect(a.path).toEqual([{itemId:1005n,itemIndex:0,mapId:1001n,representationId:1002n},{itemId:48n,itemIndex:0}]);expect(b.path![0]!.itemIndex).toBe(1);expect(Object.isFrozen(a.path)).toBe(true);expect(Object.isFrozen(a.path![0])).toBe(true);expect(new Matrix4().fromArray(a.world).determinant()).toBeLessThan(0);
 snapshot.entities.find((e:any)=>e.id===1003n)!.args[0]={kind:"aggregate",value:[ifcReal(0),ifcReal(1),ifcReal(0)]};
 const c=drain<any>(new IfcRepresentationCursor(graph,[ref],ifcIdentity(),20,500).nextSteps())!;expect(new Matrix4().fromArray(c.world).determinant()).toBeLessThan(0);
});
test("reflected boiler normals agree; opposite authored normals refuse a diagnostic",async()=>{
 const snapshot=await parseIfc4x3Step(modified()),result=await previewIfc4x3Type(snapshot,43n),mesh=result.artifact!.find((m:any)=>m.entityId===48n)!;
 const start=performance.now(),proof=drain(proveNormalFrameSteps(mesh));const elapsed=performance.now()-start;expect(proof).toBeDefined();expect(proof!.minimumDot).toBeGreaterThan(0);expect(drain(normalFrameCurrentSteps(mesh,proof!))).toBe(true);expect(elapsed).toBeLessThan(10000);
 const face=snapshot.entities.find((e:any)=>e.id===48n)!;for(const row of (face.args[1] as any).value)row.value=row.value.map((number:any)=>ifcReal(-ifcNumber(number)));
 const opposite=await previewIfc4x3Type(snapshot,43n);expect(opposite.artifact).toBeDefined();const other=opposite.artifact!.find((m:any)=>m.entityId===48n)!;expect(drain(proveNormalFrameSteps(other))).toBeUndefined();
});

test("native publication records actual occurrence and source-normal indices, and cancellation aborts",async()=>{
 const {makeIfcTexturePreviewFixture}=await import("./ifc-texture-preview-fixture.ts"),{inspectUnfencedNativeOccurrence,normalFrameCurrentSteps,authoredNormalCorrespondenceSteps}=await import("./ifc-native-normal.ts"),snapshot=await parseIfc4x3Step((await makeIfcTexturePreviewFixture({placed:true})).toString());
 const get=(id:bigint)=>snapshot.entities.find((e:any)=>e.id===id)!,face=get(48n),shape=get(46n),ref=(value:bigint)=>({kind:"reference" as const,value}),unset={kind:"unset" as const},agg=(value:any[])=>({kind:"aggregate" as const,value}),text=(value:string)=>({kind:"string" as const,value});
 face.args[1]=agg(Array.from({length:4},()=>agg([ifcReal(0),ifcReal(0),ifcReal(1)])));
 shape.args[2]=text("MappedRepresentation");shape.args[3]=agg([ref(2005n),ref(2005n)]);
 snapshot.entities.push({id:2001n,name:"IFCREPRESENTATIONMAP",args:[ref(45n),ref(2002n)]},{id:2002n,name:"IFCSHAPEREPRESENTATION",args:[ref(2n),text("Body"),text("Tessellation"),agg([ref(48n)])]},{id:2003n,name:"IFCDIRECTION",args:[agg([ifcReal(0),ifcReal(-1),ifcReal(0)])]},{id:2004n,name:"IFCCARTESIANTRANSFORMATIONOPERATOR3D",args:[unset,ref(2003n),ref(47n),ifcReal(1),unset]},{id:2005n,name:"IFCMAPPEDITEM",args:[ref(2001n),ref(2004n)]});
 const start=performance.now(),captured=await inspectTicketNativeOccurrence(snapshot),elapsed=performance.now()-start,meshes=captured!.geometry.artifact!.filter((m:any)=>m.entityId===48n);expect(meshes).toHaveLength(2);
 for(let i=0;i<2;i++){const mesh=meshes[i]!,proof=inspectUnfencedNativeOccurrence(mesh,captured!.snapshot)!;expect(proof).toBeDefined();expect(proof.itemIndex).toBe(i);expect(proof.path.map(x=>x.itemId)).toEqual([2005n,48n]);expect(new Matrix4().fromArray(proof.frame).determinant()).toBeLessThan(0);expect(drain(normalFrameCurrentSteps(mesh,proof.normal))).toBe(true);expect(inspectUnfencedNativeOccurrence(mesh,snapshot)).toBeUndefined();expect(inspectUnfencedNativeOccurrence({...mesh},captured!.snapshot)).toBeUndefined()}
 const first=meshes[0]!,witness=inspectUnfencedNativeOccurrence(first,captured!.snapshot)!,ownedFace=captured!.snapshot.entities.find((e:any)=>e.id===48n)!;
 expect(drain(authoredNormalCorrespondenceSteps(ownedFace,witness.frame,first))).toBe(true);
 const ownedAxis=captured!.snapshot.entities.find((e:any)=>e.id===2003n)!;ownedAxis.args[0]=agg([ifcReal(0),ifcReal(1),ifcReal(0)]);
 expect(drain(authoredNormalCorrespondenceSteps(ownedFace,witness.frame,first))).toBe(true);
 expect(inspectUnfencedNativeOccurrence(first,captured!.snapshot)).toBeDefined();
 for(const row of (ownedFace.args[1] as any).value)row.value=row.value.map((n:any)=>ifcReal(-ifcNumber(n)));
 expect(drain(authoredNormalCorrespondenceSteps(ownedFace,witness.frame,first))).toBe(false);
 console.log("native virtual two-occurrence preview ms",elapsed.toFixed(2));
 const controller=new AbortController();let saw=false;
 await expect(inspectTicketNativeOccurrence(snapshot,{signal:controller.signal,batchSize:1,progress(p:any){if(p.phase==="occurrence-source-normal"&&p.completed>2){saw=true;controller.abort()}}})).rejects.toThrow();expect(saw).toBe(true);
});
