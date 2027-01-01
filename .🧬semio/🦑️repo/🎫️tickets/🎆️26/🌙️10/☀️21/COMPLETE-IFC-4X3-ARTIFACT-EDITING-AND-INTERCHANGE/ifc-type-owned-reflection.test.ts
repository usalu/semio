/** 🪞 Exercises the real reflected type loader through the bounded owned-graph fence. */
import {test,expect} from "bun:test";
import {plugin} from "bun";
import {dirname,resolve} from "node:path";
import {Matrix4,Triangle,Vector3} from "three";
import {typePreviewPath,typeReflectionSource} from "./ifc-type-reflection-overlay.ts";
import {readTypeCornerWitness} from "./ifc-type-corner-witness.ts";
import {makeIfcTexturePreviewFixture} from "./ifc-texture-preview-fixture.ts";
import {parseIfc4x3Step,ifcReal} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
plugin({name:"fenced-type-reflection",setup(b){b.onLoad({filter:/type-preview[.]ts$/},({path})=>path===typePreviewPath?{contents:typeReflectionSource(),loader:"ts",resolveDir:dirname(path)}:undefined)}});
const {prepareOwnedTypePreview}=await import("./ifc-type-owned-fence.ts");
const agg=(value:any[])=>({kind:"aggregate" as const,value}),ref=(value:bigint)=>({kind:"reference" as const,value}),text=(value:string)=>({kind:"string" as const,value}),unset={kind:"unset" as const};
async function fixture(){
 const snapshot=await parseIfc4x3Step((await makeIfcTexturePreviewFixture()).toString()),get=(id:bigint)=>snapshot.entities.find(e=>e.id===id)!,face=get(48n),shape=get(46n);
 face.args[1]=agg(Array.from({length:4},()=>agg([ifcReal(0),ifcReal(0),ifcReal(1)])));shape.args[2]=text("MappedRepresentation");shape.args[3]=agg([ref(2005n)]);
 snapshot.entities.push({id:2001n,name:"IFCREPRESENTATIONMAP",args:[ref(45n),ref(2002n)]},{id:2002n,name:"IFCSHAPEREPRESENTATION",args:[ref(2n),text("Body"),text("Tessellation"),agg([ref(48n)])]},{id:2003n,name:"IFCDIRECTION",args:[agg([ifcReal(0),ifcReal(-1),ifcReal(0)])]},{id:2004n,name:"IFCCARTESIANTRANSFORMATIONOPERATOR3D",args:[unset,ref(2003n),ref(47n),ifcReal(1),unset]},{id:2005n,name:"IFCMAPPEDITEM",args:[ref(2001n),ref(2004n)]});
 return snapshot;
}
test("mapped direction changes invalidate currentness and independent normal agrees",async()=>{
 const snapshot=await fixture(),controller=new AbortController();let revision=1;
 const handle=await prepareOwnedTypePreview(snapshot,43n,{signal:controller.signal,isCurrent:()=>revision===1}),mesh=handle?.meshes.find(m=>m.entityId===48n)!;
 expect(mesh).toBeDefined();expect(handle!.current()).toBe(true);expect([...readTypeCornerWitness(mesh)!.permutation]).toEqual([0,2,1]);
 expect(new Matrix4().makeScale(1,-1,1).determinant()).toBeLessThan(0);
 for(let i=0;i<mesh.indices.length;i+=3){const p=mesh.indices.slice(i,i+3).map(id=>new Vector3(...mesh.positions[id]!)),n=new Triangle(p[0]!,p[1]!,p[2]!).getNormal(new Vector3());for(let j=0;j<3;j++)expect(n.dot(new Vector3(...mesh.normals![mesh.normalIndices![i+j]!]!))).toBeGreaterThan(0)}
 const axis=snapshot.entities.find(e=>e.id===2003n)!,old=axis.args[0];axis.args[0]=agg([ifcReal(0),ifcReal(1),ifcReal(0)]);expect(handle!.current()).toBe(false);axis.args[0]=old;expect(handle!.current()).toBe(true);
 const index=mesh.indices[0]!;mesh.indices[0]=mesh.indices[1]!;expect(handle!.current()).toBe(false);mesh.indices[0]=index;expect(handle!.current()).toBe(true);const unit=snapshot.entities.find(e=>e.id===35n)!,oldUnit=unit.args[3];unit.args[3]={kind:"enum",value:"FOOT"};expect(handle!.current()).toBe(false);unit.args[3]=oldUnit;expect(handle!.current()).toBe(true);revision++;expect(handle!.current()).toBe(false);revision--;controller.abort();expect(handle!.current()).toBe(false);
});
test("source mutation during the real preview cannot publish stale geometry",async()=>{
 const snapshot=await fixture(),controller=new AbortController(),axis=snapshot.entities.find(e=>e.id===2003n)!;let changed=false;
 const handle=await prepareOwnedTypePreview(snapshot,43n,{signal:controller.signal,isCurrent:()=>true,batchSize:1,progress(p){if(!changed&&p.phase==="type-triangulation"){changed=true;axis.args[0]=agg([ifcReal(0),ifcReal(1),ifcReal(0)])}}});expect(changed).toBe(true);expect(handle).toBeUndefined();
});
test("the complete original boiler exceeds the intentionally narrow atomic graph budget",async()=>{
 const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any"),s=await Bun.file(resolve(root,"🧪️fixtures/official/tessellation-with-pixel-texture.ifc")).text(),snapshot=await parseIfc4x3Step(s),controller=new AbortController();
 expect(await prepareOwnedTypePreview(snapshot,43n,{signal:controller.signal,isCurrent:()=>true})).toBeUndefined();
});
