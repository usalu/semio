/** 📍 Compares equivalent straight native directrix encodings and rejects discontinuity. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {indexed,straightBaseline} from "./ifc-sectioned-directrix-fixture.ts";
import vector from "./ifc-sectioned-directrix.json";

const {parseIfc4x3Step}=await import(pathToFileURL(resolve(root,"🚪️io/step.ts")).href);
const {extractIfc4x3Triangles}=await import(pathToFileURL(resolve(root,"🚪️io/geometry.ts")).href);
const render=async(source:string)=>extractIfc4x3Triangles(await parseIfc4x3Step(source));

test.each(vector.alternatives)("a monotonic straight $kind directrix matches the authored two-point preview",async variant=>{
  const baseline=await straightBaseline();
  const indices=variant.indices as number[];
  const source=variant.kind==="polyline"
    ?baseline.replace("(#40,#43)","("+indices.map(index=>"#"+(39+index)).join(",")+")")
    :variant.kind==="indexed"?indexed(baseline,indices)
    :indexed(baseline,variant.coordinates!,"("+variant.indices.map(value=>"IFCLINEINDEX(("+String(value)+"))").join(",")+")");
  const expected=await render(baseline);
  const observed=await render(source);
  expect(observed.diagnostics).toEqual([]);
  expect(observed.artifact).toEqual(expected.artifact);
  expect(observed.artifact[0].entityId).toBe(BigInt(vector.entity));
});

test.each(vector.refusals)("declines a %s section directrix without inventing geometry",async kind=>{
  const baseline=await straightBaseline();
  const polyline=baseline.replace("(#40,#43)","(#40,#41,#42,#43)");
  const source=kind==="bent"?polyline.replace("(8.,11.,2.)","(8.,11.000000000000002,2.)")
    :kind==="nonhorizontal"?polyline.replace("(8.,11.,2.)","(8.,11.,3.)")
    :kind==="backtracking"?polyline.replace("(#40,#41,#42,#43)","(#40,#42,#41,#43)")
    :kind==="duplicate"?polyline.replace("(#40,#41,#42,#43)","(#40,#41,#41,#43)")
    :kind==="disconnected"?indexed(baseline,[1,2,3,4],"(IFCLINEINDEX((1,2)),IFCLINEINDEX((3,4)))")
    :kind==="indexed arc"?indexed(baseline,[1,2,4],"(IFCARCINDEX((1,2,3)))")
    :indexed(baseline,[1,2,3,4]).replace("IFCINDEXEDPOLYCURVE(#44,$,.F.)","IFCINDEXEDPOLYCURVE(#44,$,.T.)");
  expect(source).not.toEqual(baseline);
  const observed=await render(source);
  expect(observed.artifact).toHaveLength(0);
  expect(observed.diagnostics.some((entry:{code:string;entityIds:bigint[]})=>entry.code==="geometry.sectioned-solid"&&entry.entityIds.includes(BigInt(vector.entity)))).toBe(true);
});
