import {test,expect} from "bun:test";
import {resolve} from "node:path";
import {Vector3} from "three";
import {dimensions,text,reflected} from "./ifc-t-profile-fixture.ts";
import {file,preimage,register} from "./ifc-rounded-t-overlay.ts";
const hash=new Bun.CryptoHasher("sha256").update(await Bun.file(file).bytes()).digest("hex");
if(hash===preimage)register();
else if(hash!=="f9845ed6f7dfa136563ab4ef958d33691e2db55f79cd940854cb30c3d87c1144")throw Error("Unexpected rounded T source");
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const {parseIfc4x3Step}=await import(resolve(root,"🚪️io/step.ts"));
const {extractIfc4x3Triangles}=await import(resolve(root,"🚪️io/geometry.ts"));
const {previewIfc4x3Type}=await import(resolve(root,"🚪️io/type-preview.ts"));
const vol=(m:any)=>{let n=0;for(let i=0;i<m.indices.length;i+=3){const [a,b,c]=m.indices.slice(i,i+3).map((j:number)=>new Vector3(...m.positions[j]));n+=a.dot(b.clone().cross(c))/6}return n};
const rounded=text.replace(dimensions,"4.,2.,0.5,0.5,0.1,$,$,$,$");
const area=2*.5+.5*(4-.5)+2*(1-Math.PI/4)*.1**2;
test("official repeated T fillet renders all nine missing beams",async()=>{
 const source=await Bun.file(resolve(root,"🧪️fixtures/official/beam-parametric-cross-section.ifc")).text();
 const snapshot=await parseIfc4x3Step(source),before=structuredClone(snapshot),out=await extractIfc4x3Triangles(snapshot);
 expect(out.artifact).toHaveLength(18);
 const target=new Set(Array.from({length:9},(_,i)=>BigInt(2000+100*i)));
 expect(out.artifact!.filter((m:any)=>target.has(m.productId)).length).toBe(9);
 expect(out.diagnostics.filter((d:any)=>d.severity==="error")).toHaveLength(0);
 const ideal=(150*10.7+7.1*(150-10.7)+2*(1-Math.PI/4)*15**2)*3000/1e9;
 const ifcOpenShellVolume=0.008071842027793225;
 for(const mesh of out.artifact!.filter((m:any)=>target.has(m.productId))){
  const volume=Math.abs(vol(mesh));
  expect(Math.abs(volume-ideal)).toBeLessThan(2e-6);
  expect(Math.abs(volume-ifcOpenShellVolume)).toBeLessThan(2e-6);
 }
 expect(snapshot).toEqual(before);
});
test("placed and reflected mapped geometry honor independent ideal area",async()=>{
 const snap=await parseIfc4x3Step(rounded),a=await extractIfc4x3Triangles(snap),b=await previewIfc4x3Type(snap,111n);
 const mesh=a.artifact?.find((x:any)=>x.productId===16n);
 expect(mesh).toBeDefined();expect(b.artifact).toHaveLength(1);
 expect(Math.abs(Math.abs(vol(mesh))-area*3)).toBeLessThan(.0001);
 expect(Math.abs(Math.abs(vol(b.artifact![0]))-area*3)).toBeLessThan(.0001);
 const mapped=await previewIfc4x3Type(await parseIfc4x3Step(reflected.replace(dimensions,"4.,2.,0.5,0.5,0.1,$,$,$,$")),111n);
 expect(mapped.artifact).toHaveLength(1);expect(Math.abs(Math.abs(vol(mapped.artifact![0]))-area*3)).toBeLessThan(.0001);
});
test("invalid tangent overlap, options and source precision refuse",async()=>{
 for(const args of ["4.,2.,0.5,0.5,-0.1,$,$,$,$","4.,2.,0.5,0.5,0.75,$,$,$,$","4.,2.,0.5,0.5,4.,$,$,$,$","4.,2.,0.5,0.5,0.1,0.1,$,$,$","4.,2.,0.5,0.5,0.1,$,$,0.1,$","4.,2.,0.5,0.5,1.E-320,$,$,$,$"]){
  const snap=await parseIfc4x3Step(text.replace(dimensions,args)),a=await extractIfc4x3Triangles(snap),b=await previewIfc4x3Type(snap,111n);
  expect(a.artifact?.some((m:any)=>m.productId===16n)??false,args).toBe(false);expect(b.artifact?.length??0,args).toBe(0);
 }
});
test("segment and mesh limits and original cancellation apply",async()=>{
 const snap=await parseIfc4x3Step(rounded);
 for(const options of [{maxValues:20},{curveSampling:{maxSegments:8}}]){
  const r=await previewIfc4x3Type(snap,111n,options);expect(r.artifact?.length??0).toBe(0);
 }
 const c=new AbortController();let started=false;
 await expect(previewIfc4x3Type(snap,111n,{batchSize:1,signal:c.signal,progress:(x:any)=>{if(x.phase==="type-extrusion"&&x.completed>0){started=true;c.abort()}}})).rejects.toThrow();
 expect(started).toBe(true);
});

test("rounded solids are closed and zero preserves the square profile",async()=>{
 const square=await previewIfc4x3Type(await parseIfc4x3Step(text),111n);
 const zero=await previewIfc4x3Type(await parseIfc4x3Step(text.replace(dimensions,"4.,2.,0.5,0.5,0.,0.,0.,0.,0.")),111n);
 expect(zero.artifact).toEqual(square.artifact);
 for(const source of [rounded,reflected.replace(dimensions,"4.,2.,0.5,0.5,0.1,$,$,$,$")]){
  const result=await previewIfc4x3Type(await parseIfc4x3Step(source),111n),m=result.artifact![0]!,edges=new Map<string,{n:number;balance:number}>();
  for(let i=0;i<m.indices.length;i+=3)for(const [a,b] of [[m.indices[i],m.indices[i+1]],[m.indices[i+1],m.indices[i+2]],[m.indices[i+2],m.indices[i]]]){
   const k=[a,b].sort((x,y)=>x-y).join(":"),e=edges.get(k)??{n:0,balance:0};e.n++;e.balance+=a<b?1:-1;edges.set(k,e);
  }
  expect([...edges.values()].every(e=>e.n===2&&e.balance===0)).toBe(true);
 }
});
test("language-neutral independent area vectors bound tessellation error",async()=>{
 const rows=await Bun.file(import.meta.dir+"/ifc-rounded-t-cases.json").json();
 for(const row of rows){
  const source=text.replace(dimensions,row.args),out=await previewIfc4x3Type(await parseIfc4x3Step(source),111n);
  expect(out.artifact).toHaveLength(1);
  const ideal=(row.width*row.flange+row.web*(row.depth-row.flange)+2*(1-Math.PI/4)*row.radius**2)*row.length;
  expect(Math.abs(Math.abs(vol(out.artifact![0]))-ideal)).toBeLessThan(row.maxVolumeError);
 }
});

test("rounded profile refuses transformed point collapse",async()=>{
 const source=rounded.replace("#1=IFCCARTESIANPOINT((0.,0.,0.));","#1=IFCCARTESIANPOINT((1.E20,0.,0.));");
 expect(source).not.toBe(rounded);
 const snap=await parseIfc4x3Step(source),a=await extractIfc4x3Triangles(snap),b=await previewIfc4x3Type(snap,111n);
 expect(a.artifact?.some((m:any)=>m.productId===16n)??false).toBe(false);
 expect(b.artifact?.length??0).toBe(0);
});

test("rotated profile and oblique extrusion retain physical volume",async()=>{
 const source=rounded.replace("#11=IFCAXIS2PLACEMENT2D(#10,$);","#11=IFCAXIS2PLACEMENT2D(#10,#112);\n#112=IFCDIRECTION((0.,1.));\n#113=IFCDIRECTION((0.,1.,-1.));").replace("#13=IFCEXTRUDEDAREASOLID(#12,#4,#2,3.);","#13=IFCEXTRUDEDAREASOLID(#12,#4,#113,3.);");
 expect(source).not.toBe(rounded);
 const out=await previewIfc4x3Type(await parseIfc4x3Step(source),111n);
 expect(out.artifact).toHaveLength(1);
 expect(Math.abs(Math.abs(vol(out.artifact![0]))-area*3/Math.sqrt(2))).toBeLessThan(.0001);
});
test("original cancellation remains active after multiple profile steps",async()=>{
 const snap=await parseIfc4x3Step(rounded);
 for(const limit of [20,40,60]){
  const controller=new AbortController();let reached=0;
  await expect(previewIfc4x3Type(snap,111n,{batchSize:1,signal:controller.signal,progress:(x:any)=>{if(x.phase==="type-extrusion"&&x.completed>=limit){reached=x.completed;controller.abort()}}})).rejects.toThrow();
  expect(reached).toBeGreaterThanOrEqual(limit);
 }
});
