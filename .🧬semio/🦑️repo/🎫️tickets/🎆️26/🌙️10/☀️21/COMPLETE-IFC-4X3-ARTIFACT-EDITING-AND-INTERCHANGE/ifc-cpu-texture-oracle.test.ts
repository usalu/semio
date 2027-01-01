/** 🧪 Compares independently computed rational pixels to the neutral sample raster. */
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {rasterizeMixedSamples,type MixedSampleScene} from "./ifc-mixed-sample-raster.ts";
import sceneData from "./ifc-mixed-sample-raster-case.json";
import expected from "./ifc-cpu-texture-oracle.expected.json";

const scene=sceneData as unknown as MixedSampleScene;
const a=[[0,0,-.5,-.5],[8.125,0,2.5,-.5],[0,8.125,-.5,2.5]] as const;
const b=[[0,0,.75,.75],[8.125,0,1.75,.75],[0,8.125,.75,1.75]] as const;
const variants={
 repeat_s:{...scene,layers:scene.layers.map(face=>({...face,axis:"s" as const}))},
 repeat_t:{...scene,layers:scene.layers.map(face=>({...face,axis:"t" as const}))},
 overlap_st:{...scene,layers:[{axis:"s" as const,vertices:a},{axis:"t" as const,vertices:b}]},
 overlap_ts:{...scene,layers:[{axis:"t" as const,vertices:b},{axis:"s" as const,vertices:a}]},
};
test("Fraction oracle matches exact resolved bytes for wrap axes and ordered overlapping faces",()=>{
 for(const [name,input] of Object.entries(variants)){
  const result=rasterizeMixedSamples(input);let step=result.next();while(!step.done)step=result.next();
  const want=expected[name as keyof typeof expected];
  expect([...step.value]).toEqual(want.rgba);
  expect(createHash("sha256").update(step.value).digest("hex")).toBe(want.sha256);
 }
});
