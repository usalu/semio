import { readFile } from "node:fs/promises";
import { expect, test } from "bun:test";
import Ajv from "ajv/dist/2020";
import cases from "./placed-opening-cases.json";
import schema from "./placed-opening.schema.json";
import { parseIfc4x3Step } from "../step.ts";
import { extractIfc4x3Triangles, IfcGeometryGraph, ifcMultiply } from "../geometry.ts";
import { captureIfcGeometryControl } from "../geometry/control.ts";
import { IfcBooleanWork } from "../geometry/boolean.ts";

const source = () => readFile(new URL("../../🧪️fixtures/" + cases.source, import.meta.url), "utf8");
const volume = (mesh: {positions: number[][];indices: number[]}) => {
  let total = 0;
  for (let i=0;i<mesh.indices.length;i+=3) {
    const [a,b,c]=mesh.indices.slice(i,i+3).map(index=>mesh.positions[index]!);
    total += (a![0]!*(b![1]!*c![2]!-b![2]!*c![1]!)+a![1]!*(b![2]!*c![0]!-b![0]!*c![2]!)+a![2]!*(b![0]!*c![1]!-b![1]!*c![0]!))/6;
  }
  return Math.abs(total);
};
async function setup(options: Parameters<typeof captureIfcGeometryControl>[0] = {}) {
  const snapshot = await parseIfc4x3Step(await source()), captured = captureIfcGeometryControl({batchSize:4096,...options});
  const graph = (await IfcGeometryGraph.capture(snapshot,captured)).artifact!;
  const context = graph.lookup(5n)!, parent = context.name === "IFCGEOMETRICREPRESENTATIONSUBCONTEXT" ? graph.ref(context.args[6]) : context;
  const operands = await Promise.all([cases.host,...cases.openings].map(async row => ({
    item: graph.lookup(BigInt(row.item))!,
    world: ifcMultiply(graph.axis(parent.args[4]),await graph.placementAsync(graph.lookup(BigInt(row.product))!.args[5],captured))
  })));
  return {snapshot,captured,graph,operands,work:new IfcBooleanWork(captured,captured.booleanEvaluation,captured.curveSampling)};
}
test("placed-opening vector has a closed neutral schema",()=>expect(new Ajv({strict:true}).compile(schema)(cases)).toBe(true));
test("separately placed source operands share one owned subtraction and match the independent Three sampled volume",async()=>{
  const {snapshot,captured,graph,operands,work}=await setup({booleanEvaluation:{maxWork:20_000_000}});
  const before=structuredClone(snapshot),visited=new Set<bigint>();
  try {
    const result=await work.subtractPlaced(graph,operands,await graph.lengthScaleAsync(captured),captured.maxValues!,visited);
    expect(result.kind).toBe("mesh");
    if(result.kind==="mesh")expect(volume(result.mesh)).toBeCloseTo(cases.volume,9);
    expect([...visited]).toEqual([313n,322n,333n]);
    expect(work.work).toBeGreaterThan(0);
    expect(work.usedValues).toBe(0);
    expect(snapshot).toEqual(before);
  } finally {work.close();}
});
test("placed subtraction observes the cumulative grant and releases owned values on refusal",async()=>{
  const {captured,graph,operands,work}=await setup({booleanEvaluation:{maxWork:1}});
  try {
    await expect(work.subtractPlaced(graph,operands,await graph.lengthScaleAsync(captured),captured.maxValues!,new Set())).rejects.toThrow();
    expect(work.usedValues).toBe(0);
  } finally {work.close();}
});
test("placed subtraction cancels during original controlled evaluation without retaining operands",async()=>{
  const controller=new AbortController();let reached=false;
  const {captured,graph,operands,work}=await setup({batchSize:1,signal:controller.signal,progress:e=>{if(e.phase==="boolean-work"&&e.completed>1000){reached=true;controller.abort();}}});
  try {
    await expect(work.subtractPlaced(graph,operands,await graph.lengthScaleAsync(captured),captured.maxValues!,new Set())).rejects.toThrow();
    expect(reached).toBe(true);
    expect(work.usedValues).toBe(0);
  } finally {work.close();}
});

test("independent placed transactions share one cumulative budget",async()=>{
  const {captured,graph,operands,work}=await setup({booleanEvaluation:{maxWork:9_000_000}});
  try {
    const scale=await graph.lengthScaleAsync(captured);
    expect((await work.subtractPlaced(graph,operands,scale,captured.maxValues!,new Set())).kind).toBe("mesh");
    const spent=work.work;
    await expect(work.subtractPlaced(graph,operands,scale,captured.maxValues!,new Set())).rejects.toThrow();
    expect(work.work).toBeGreaterThan(spent);
    expect(work.usedValues).toBe(0);
  } finally {work.close();}
});
test("source identity is checked before accepting a placed operand",async()=>{
  const {captured,graph,operands,work}=await setup();
  try {
    const scale=await graph.lengthScaleAsync(captured),forged={...operands[0]!,item:structuredClone(operands[0]!.item)};
    expect(()=>work.subtractPlaced(graph,[forged,operands[1]!],scale,captured.maxValues!,new Set())).toThrow();
    expect(work.work).toBe(0);
    expect(work.usedValues).toBe(0);
  } finally {work.close();}
});

test("actual extraction atomically commits a completed host cut without cutter display",async()=>{
  const snapshot=await parseIfc4x3Step(await source()),before=structuredClone(snapshot);
  const result=await extractIfc4x3Triangles(snapshot,{batchSize:4096,booleanEvaluation:{maxWork:8_000_000}});
  const host=result.artifact?.filter(mesh=>mesh.productId===303n)??[];
  expect(host).toHaveLength(1);
  expect(volume(host[0]!)).toBeCloseTo(cases.volume,9);
  expect(result.artifact?.some(mesh=>mesh.productId===325n||mesh.productId===336n)).toBe(false);
  expect(result.diagnostics.filter(d=>d.code==="geometry.opening-subtraction")).toEqual([]);
  expect(snapshot).toEqual(before);
});
test("failed host subtraction preserves uncut meshes and reports the opening refusal",async()=>{
  const snapshot=await parseIfc4x3Step(await source());
  const result=await extractIfc4x3Triangles(snapshot,{batchSize:4096,booleanEvaluation:{maxWork:1}});
  expect(result.artifact?.some(mesh=>mesh.productId===303n)).toBe(true);
  expect(result.artifact?.some(mesh=>mesh.productId===325n)).toBe(true);
  expect(result.diagnostics.some(d=>d.code==="geometry.opening-subtraction"&&d.message.includes("boolean-work-limit"))).toBe(true);
});

test("duplicate opening relations refuse atomically without hiding source geometry",async()=>{
  const snapshot=await parseIfc4x3Step(await source()),relation=snapshot.entities.find(entity=>entity.id===339n)!;
  relation.args[5]={kind:"reference",value:325n};
  const result=await extractIfc4x3Triangles(snapshot,{booleanEvaluation:{maxWork:8_000_000}});
  expect(result.artifact?.some(mesh=>mesh.productId===303n)).toBe(true);
  expect(result.artifact?.some(mesh=>mesh.productId===325n)).toBe(true);
  expect(result.diagnostics.some(d=>d.code==="geometry.opening-subtraction"&&d.message.includes("Distinct declared"))).toBe(true);
});
test("cancellation during actual placed opening subtraction propagates without a partial result",async()=>{
  const snapshot=await parseIfc4x3Step(await source()),controller=new AbortController();let reached=false;
  await expect(extractIfc4x3Triangles(snapshot,{batchSize:128,signal:controller.signal,booleanEvaluation:{maxWork:8_000_000},progress:event=>{
    if(event.phase==="boolean-work"&&event.completed>1000){reached=true;controller.abort();}
  }})).rejects.toThrow("io.cancelled");
  expect(reached).toBe(true);
});
