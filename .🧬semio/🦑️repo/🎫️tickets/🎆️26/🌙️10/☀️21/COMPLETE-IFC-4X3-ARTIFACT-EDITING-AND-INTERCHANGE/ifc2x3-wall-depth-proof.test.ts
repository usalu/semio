import rules from "./ifc2x3-wall-depth-cases.json";
import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {createRequire} from "node:module";
import {proveWallDepth} from "./ifc2x3-wall-depth-proof.ts";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base"),source=readFileSync(resolve(root,"🧪️tests/🧫️fixtures/🏥️wellness-center-sama-street-level/🏥️wellness-center-sama-street-level.ifc"),"utf8"),{decodeIfc2x3}=await import(resolve(root,"🚪️io/🟦️.ts"));
const control={signal:new AbortController().signal,yieldControl:async()=>{},progress:()=>{}},proof=(s:string)=>proveWallDepth(decodeIfc2x3(s),270549n,"1",()=>"1",control);

import {nativeDepthSlotScript} from "./ifc2x3-depth-slot-fixture.ts";
test("STEP scanner isolates the exact original native depth token",async()=>{
  const process=Bun.spawn(["repo","tools","exec","--light","bun","--",nativeDepthSlotScript],{stdout:"pipe",stderr:"pipe"});
  const [code,output,errors]=await Promise.all([process.exited,new Response(process.stdout).text(),new Response(process.stderr).text()]);
  expect(code,errors).toBe(0);
  const row=output.split("\n").find(line=>line.startsWith('{"nativeDepthSlot":'));
  const slot=JSON.parse(row??"{}").nativeDepthSlot;
  expect(slot?.original).toBe("450.");
  expect(slot?.changed).toBe("600.");
  expect(slot?.samePrefix).toBe(true);
  expect(slot?.sameSuffix).toBe(true);
  expect(slot?.unsupportedRefused).toBe(true);
},30000);
test("authentic wall has private direct body, separate axis and millimetre unit",async()=>{const p=await proof(source);expect([p.shape,p.axis,p.body,p.solid,p.profile,p.unit,p.scale10]).toEqual([270547n,270534n,270545n,270541n,270539n,42n,-3]);expect(p.scene.meshes[0].triangles.length).toBe(12)});
test("shared solid and alternate representation are refused",async()=>{for(const changed of [source.replace("#523119= IFCSHAPEREPRESENTATION(#117,'Body','SweptSolid',(#523115));","#523119= IFCSHAPEREPRESENTATION(#117,'Body','SweptSolid',(#270541));"),source.replace("(#270534,#270545)","(#270534,#270545,#523119)")]){expect(changed).not.toBe(source);await expect(proof(changed)).rejects.toThrow()}});
test("WebIFC independently observes physical depth and unchanged neighboring wall",async()=>{const web=createRequire(import.meta.url)(resolve(import.meta.dirname,"🗑️generated/web-ifc-proof/web-ifc-api-node.js")),api=new web.IfcAPI();await api.Init();const measure=(text:string,id:number)=>{const model=api.OpenModel(new TextEncoder().encode(text));try{const mesh=api.GetFlatMesh(model,id);expect(mesh.geometries.size()).toBe(1);const part=mesh.geometries.get(0),g=api.GetGeometry(model,part.geometryExpressID);try{const v=api.GetVertexArray(g.GetVertexData(),g.GetVertexDataSize()),m=part.flatTransformation,lo=[Infinity,Infinity,Infinity],hi=[-Infinity,-Infinity,-Infinity];for(let i=0;i<v.length;i+=6)for(let k=0;k<3;k++){const x=m[12+k]+v[i]*m[k]+v[i+1]*m[4+k]+v[i+2]*m[8+k];lo[k]=Math.min(lo[k],x);hi[k]=Math.max(hi[k],x)}return {lo,hi}}finally{g.delete()}}finally{api.CloseModel(model)}};try{const old="#270541= IFCEXTRUDEDAREASOLID(#270539,#270540,#19,450.);",external=process.env.IFC_WALL_EXPORT,token=external?"600.5":"600.",target=old.replace("450.",token),edited=external?readFileSync(resolve(import.meta.dirname,"🗑️generated",external),"utf8"):source.replace(old,target);expect(edited).toBe(source.replace(old,target));const a=measure(source,270549),b=measure(edited,270549),neighbor=measure(source,523123),neighborAfter=measure(edited,523123);expect(b.hi[1]-b.lo[1]).toBeCloseTo(Number(token)/1000,5);expect(a.hi[1]-a.lo[1]).toBeCloseTo(0.45,5);expect(neighborAfter).toEqual(neighbor);expect(edited.replace(target,old)).toBe(source);const p=await proof(edited);expect(p.scene.meshes[0].triangles.length).toBe(12)}finally{api.Dispose()}});

test("wall depth proof refuses openings, ambiguous unit declarations and cancelled reads",async()=>{
  for(const vector of rules.refusals){
    const changed=source.replace(vector.from,vector.to);
    expect(changed).not.toBe(source);
    await expect(proof(changed)).rejects.toThrow("ifc.wall-depth.unsupported");
  }
  const abort=new AbortController();
  const stopped={...control,signal:abort.signal,progress:()=>abort.abort()};
  await expect(proveWallDepth(decodeIfc2x3(source),270549n,"1",()=>"1",stopped)).rejects.toThrow();
  let revision="1";
  const concurrent={...control,yieldControl:async()=>{revision="2";}};
  await expect(proveWallDepth(decodeIfc2x3(source),270549n,"1",()=>revision,concurrent)).rejects.toThrow("ifc.wall-depth.stale");
});
