/** ⏱️ Measures native solid-validation phases on the pinned original beam. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { plugin } from "bun";
import { ifcAdaptiveSweepOverlay, triangulated } from "./ifc-adaptive-sweep-overlay.ts";

const artifact = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc");
const schema = resolve(artifact, "🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const kernel = resolve(artifact, "📐️geometry/🧊️boolean/🟦️.ts");
const file = resolve(schema, "🧪️fixtures/official/beam-curved-i-shape-tessellated.ifc");
const digest = (value: string | Buffer) => createHash("sha256").update(value).digest("hex");
const source = await readFile(file);
assert.equal(digest(source), "aaf49fa0c33cb7d19d53b9d5f6e8a3f2d7c79356238eff3b973a10f2cfff0fd7");

const mode = Bun.argv[2] ?? "control";
assert.ok(["control","trace","adaptive","adaptive-trace","pairs","adaptive-pairs","adaptive-cancel"].includes(mode));
const tracing=mode.endsWith("trace"),candidate=mode.startsWith("adaptive")?ifcAdaptiveSweepOverlay():undefined;
const phases: Record<string, number>[] = [];
const checkingPairs=mode.endsWith("pairs"),pairs:string[]=[];
const cancelling=mode.endsWith("cancel");
let cancellation:AbortController|undefined;
let text = candidate?.get(kernel) ?? await readFile(kernel, "utf8");
if (tracing) {
  const self = candidate ? "selfIntersectionsSteps(mesh,control,ownedPreview)" : "selfIntersectionsSteps(mesh,control)";
  const replace = (before: string, after: string) => {
    assert.equal(text.split(before).length, 2, before);
    text = text.replace(before, () => after);
  };
  replace(" yield* triangleMeshSteps(mesh,control);if(!mesh.triangles.length)return;",
    " const nativeTraceStart=performance.now();yield* triangleMeshSteps(mesh,control);if(!mesh.triangles.length)return;const nativeTraceInputs=performance.now();");
  replace(" const index=yield* VertexIndex.buildSteps(mesh.vertices,control);for(const key of edges.keys())",
    " const nativeTraceTopo=performance.now();const index=yield* VertexIndex.buildSteps(mesh.vertices,control);const nativeTraceIndex=performance.now();for(const key of edges.keys())");
  replace(" yield* "+self+";yield* shellWindingSteps(mesh,edges,control);let value=0;",
    " const nativeTraceEdges=performance.now();yield* "+self+";const nativeTraceIntersections=performance.now();yield* shellWindingSteps(mesh,edges,control);globalThis.ifcNativeSolidTrace({vertices:mesh.vertices.length,triangles:mesh.triangles.length,inputs:nativeTraceInputs-nativeTraceStart,topology:nativeTraceTopo-nativeTraceInputs,vertexIndex:nativeTraceIndex-nativeTraceTopo,edgeQueries:nativeTraceEdges-nativeTraceIndex,selfIntersections:nativeTraceIntersections-nativeTraceEdges,winding:performance.now()-nativeTraceIntersections});let value=0;");
  replace(" const within=(p:SolidPoint,t:SolidPoint[],normal:SolidPoint):boolean=>", " globalThis.ifcNativeSolidOverlap(rows);const within=(p:SolidPoint,t:SolidPoint[],normal:SolidPoint):boolean=>");
  Object.assign(globalThis, { ifcNativeSolidOverlap(rows: { low: number[]; high: number[] }[]) {
    if (rows.length !== 8112) return;
    const counts = [0, 1, 2].map(axis => {
      const starts = rows.map(row => row.low[axis]!).sort((a, b) => a - b);
      const ends = rows.map(row => row.high[axis]! + 1e-9).sort((a, b) => a - b);
      let before = 0, pairs = 0;
      for (let at = 0; at < starts.length; at++) {
        while (before < at && ends[before]! < starts[at]!) before++;
        pairs += at - before;
      }
      return pairs;
    });
    const extentToSpan = [0, 1, 2].map(axis => {
      let low = Infinity, high = -Infinity, span = 0;
      for (const row of rows) {
        low = Math.min(low, row.low[axis]!);
        high = Math.max(high, row.high[axis]!);
        span += row.high[axis]! - row.low[axis]! + 2e-9;
      }
      return (high - low) / span;
    });
    console.log(JSON.stringify({ boundsOverlap: counts, extentToSpan }));
  } });
  Object.assign(globalThis, { ifcNativeSolidTrace: (phase: Record<string, number>) => phases.push(phase) });
}
if (checkingPairs) {
  const anchor="const common=row(control,()=>a.ids.filter";
  assert.equal(text.split(anchor).length,2);
  text=text.replace(anchor,"globalThis.ifcPairTrace(a.ids,b.ids);"+anchor);
  Object.assign(globalThis,{ifcPairTrace:(a:number[],b:number[])=>pairs.push(a.join(":")+"/"+b.join(":"))});
}
if (cancelling) {
  const anchor=" yield* sortSolidSteps(rows,(a,b)=>a.low[axis]-b.low[axis]);";
  assert.equal(text.split(anchor).length,2);
  text=text.replace(anchor,anchor+"globalThis.ifcCancelSweep(axis);");
  Object.assign(globalThis,{ifcCancelSweep:(axis:number)=>{if(!cancellation)return;assert.equal(axis,1);cancellation.abort();}});
}
if(tracing || candidate || checkingPairs) {
  plugin({ name: "ifc-solid-validation-phase-measurement", setup(builder) {
    builder.onLoad({ filter: /🧊️boolean[\\/]🟦️[.]ts$/u }, ({ path }) => {
      assert.equal(path, kernel);
      return { contents: text, loader: "ts" };
    });
    if(candidate)builder.onLoad({filter:/[\\/]triangulated[.]ts$/u},({path})=>{
      assert.equal(path, triangulated);
      return {contents:candidate.get(path)!,loader:"ts"};
    });
  } });
}
const { parseIfc4x3Step } = await import(pathToFileURL(resolve(schema, "🚪️io/step.ts")).href);
const { extractIfc4x3Triangles } = await import(pathToFileURL(resolve(schema, "🚪️io/geometry.ts")).href);
const snapshot = await parseIfc4x3Step(source.toString("utf8"), { batchSize: 4096 });
if(cancelling){
  cancellation=new AbortController();
  await assert.rejects(extractIfc4x3Triangles(snapshot,{signal:cancellation.signal,batchSize:128}),/cancelled|aborted/i);
  assert.ok(cancellation.signal.aborted);
  cancellation=undefined;
  console.log(JSON.stringify({ cancelledAfterAdaptiveSort: true }));
}
for (let run = 0; run < (cancelling?1:3); run++) {
  phases.length = 0;
  pairs.length = 0;
  const start = performance.now();
  const output = await extractIfc4x3Triangles(snapshot, { batchSize: 4096 });
  const result = JSON.stringify(output, (_, value) => typeof value === "bigint" ? String(value) : value);
  assert.ok(output.artifact?.length);
  if (tracing) assert.ok(phases.some(phase => phase.triangles === 8112));
  const elapsed=performance.now()-start;
  if(checkingPairs)assert.ok(pairs.length>0);
  console.log(JSON.stringify({ run, mode, elapsed, output: digest(result), phases, ...checkingPairs?{pairs:pairs.length,orientedPairs:digest(pairs.sort().join("\n"))}:{} }));
}
