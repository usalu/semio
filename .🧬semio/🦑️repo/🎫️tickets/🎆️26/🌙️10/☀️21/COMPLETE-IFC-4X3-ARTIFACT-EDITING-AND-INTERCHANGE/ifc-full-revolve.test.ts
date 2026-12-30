import assert from "node:assert/strict";
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {makeRevolveFixture} from "./ifc-revolve-fixture.ts";
import cases from "./ifc-full-revolve-cases.json";
import Ajv from "ajv/dist/2020";
import schema from "./ifc-full-revolve.schema.json";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any"), modulePath=resolve(root,"🚪️io/geometry.ts");
if(process.env.IFC_FULL_REVOLVE_OVERLAY==="1") (await import("./ifc-full-revolve-overlay.ts")).register();
const {extractIfc4x3Triangles}=await import(modulePath);
const {parseIfc4x3Step}=await import(resolve(root,"🚪️io/step.ts"));

async function fixture(angle:string,unit:string) {
  let source=(await makeRevolveFixture("full-turn")).replace("#13=IFCREVOLVEDAREASOLID(#12,#4,#19,6.283185307179586);","#13=IFCREVOLVEDAREASOLID(#12,#4,#19,"+angle+");");
  if(unit==="degree")source=source.replace("#7=IFCUNITASSIGNMENT((#6,#24));","#7=IFCUNITASSIGNMENT((#6,#25));").replace("#24=IFCSIUNIT(*,.PLANEANGLEUNIT.,$,.RADIAN.);","#24=IFCSIUNIT(*,.PLANEANGLEUNIT.,$,.RADIAN.);\n#25=IFCCONVERSIONBASEDUNIT(#26,.PLANEANGLEUNIT.,'DEGREE',#27);\n#26=IFCDIMENSIONALEXPONENTS(0,0,0,0,0,0,0);\n#27=IFCMEASUREWITHUNIT(IFCPLANEANGLEMEASURE(0.017453292519943295),#24);");
  return source;
}

test("full-revolution fixture schema",()=>{const validate=new Ajv({strict:true}).compile(schema);expect(validate(cases)).toBe(true);expect(validate({...cases,unexpected:true})).toBe(false);});
for(const vector of cases.vectors)test(vector.id,async()=>{
  const text=await fixture(vector.angle,vector.unit);
  const result=await extractIfc4x3Triangles(await parseIfc4x3Step(text));
  const mesh=result.artifact?.find(x=>x.entityId===13n&&x.productId===16n);
  if(vector.extent==="refused"){expect(mesh).toBeUndefined();return;}
  assert.ok(mesh,"A full turn must produce the chosen product mesh");
  const edges=new Map<string,[number,number]>();
  let volume=0;
  for(let i=0;i<mesh.indices.length;i+=3){
    const tri=mesh.indices.slice(i,i+3);
    const [a,b,c]=tri.map(v=>mesh.positions[v]!);
    volume+=(a![0]*(b![1]*c![2]-b![2]*c![1])+a![1]*(b![2]*c![0]-b![0]*c![2])+a![2]*(b![0]*c![1]-b![1]*c![0]))/6;
    for(let k=0;k<3;k++){
      const left=tri[k]!,right=tri[(k+1)%3]!,key=left<right?left+":"+right:right+":"+left;
      const tally=edges.get(key)??[0,0];tally[0]++;tally[1]+=left<right?1:-1;edges.set(key,tally);
    }
  }
  expect([...edges.values()].every(([count,balance])=>count===2&&balance===0)).toBe(true);
  expect(mesh.positions.length-edges.size+mesh.indices.length/3).toBe(0);
  expect(new Set(mesh.positions.map(p=>p.join(","))).size).toBe(mesh.positions.length);
  const {width,depth,centroidRadius}=cases.profile,analytic=2*Math.PI*width*depth*centroidRadius;
  expect(Math.abs(volume-analytic)).toBeLessThan(analytic*.003);
  if(process.env.IFC_FULL_REVOLVE_CAPTURE&&vector.unit==="radian") await Bun.write(process.env.IFC_FULL_REVOLVE_CAPTURE,JSON.stringify({source:text,positions:mesh.positions,indices:mesh.indices}));
});
