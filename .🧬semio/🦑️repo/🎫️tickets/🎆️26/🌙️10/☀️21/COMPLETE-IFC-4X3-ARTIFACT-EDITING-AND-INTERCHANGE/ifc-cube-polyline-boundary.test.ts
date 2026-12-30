/** 🧪 Checks authored AdvancedBrep polyline boundaries on the source-owned graph. */
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {resolve} from "node:path";
import Ajv2020 from "ajv/dist/2020";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import schema from "./ifc-cube-polyline-boundary.schema.json";
import witness from "./ifc-cube-polyline-boundary.json";

const {parseIfc4x3Step}=await import(resolve(root,"🚪️io/step.ts"));
const {inspectAdvancedBoundarySteps}=await import(resolve(root,"🚪️io/geometry/advanced-boundary.ts"));
const source=await Bun.file(resolve(root,"🧪️fixtures/official/cube-advanced-brep.ifc")).bytes();
const snapshot=await parseIfc4x3Step(new TextDecoder().decode(source));
const original=new Map(snapshot.entities.map((entity:{id:bigint})=>[entity.id,entity]));
const itemId=BigInt(witness.brep);

function inspect(lookup:Parameters<typeof inspectAdvancedBoundarySteps>[0],maxNodes=4096,signal?:AbortSignal){
  const steps=inspectAdvancedBoundarySteps(lookup,itemId,{maxNodes,signal});
  for(;;){
    const step=steps.next();
    if(step.done)return step.value;
  }
}

test("original reports the independently validated authored 2D polylines",async()=>{
  const ajv=new Ajv2020({strict:true});
  expect(ajv.validate(schema,witness)).toBe(true);
  expect(createHash("sha256").update(source).digest("hex")).toBe(witness.fixtureSha256);
  const byEdge=(a:{edge:number},b:{edge:number})=>a.edge-b.edge;
  const result=inspect(id=>original.get(id));
  expect(result.complete).toBe(true);
  expect(result.findings.filter((f:{kind:string})=>f.kind==="two-dimensional-polyline").map((f:{edgeId:bigint;curveId:bigint})=>({edge:Number(f.edgeId),curve:Number(f.curveId)})).sort(byEdge)).toEqual(witness.chains);
});

test("incomplete or canceled traversal cannot publish an observation",()=>{
  const missing=BigInt(witness.chains[0]!.curve);
  expect(inspect(id=>id===missing?undefined:original.get(id))).toMatchObject({complete:false,findings:[]});
  expect(inspect(id=>original.get(id),12)).toEqual({complete:false,visited:12,findings:[]});
  const controller=new AbortController();
  const steps=inspectAdvancedBoundarySteps(id=>original.get(id),itemId,{maxNodes:4096,signal:controller.signal});
  expect(steps.next().done).toBe(false);
  controller.abort();
  expect(()=>steps.next()).toThrow();
});

test("uniform 3D points produce no dimensional observation while mixed points refuse",()=>{
  const changed=new Map(original);
  for(const {curve} of witness.chains){
    const row=changed.get(BigInt(curve));
    for(const entry of row.args[0].value){
      const point=changed.get(entry.value);
      const coords=point.args[0].value;
      changed.set(point.id,{...point,args:[{...point.args[0],value:[...coords,{kind:"real",value:{bits:0n}}]}]});
    }
  }
  expect(inspect(id=>changed.get(id))).toMatchObject({complete:true,findings:[]});
  const firstCurve=changed.get(BigInt(witness.chains[0]!.curve));
  const point=firstCurve.args[0].value[0].value;
  changed.set(point,original.get(point));
  expect(inspect(id=>changed.get(id))).toMatchObject({complete:false,findings:[]});
});
