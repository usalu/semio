import { plugin } from "bun";
import { readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import assert from "node:assert/strict";

const root=import.meta.dir;
const fixture=JSON.parse(await readFile(join(root,"brush-cap-browser-fixture.json"),"utf8"));
const target=join(root,"🔬️raster-browser-workflow.ts");
let source=await readFile(target,"utf8");
const replace=(before:string,after:string)=>{
  assert.equal(source.split(before).length,2,"Workflow probe anchor must match once");
  source=source.replace(before,after);
};
replace('    const vertices = twoPoint ? [[24,30], [100,30]] : [[24,30], [100,30], [100,95], [30,95]];',
`    const capFixture = ${JSON.stringify(fixture)};
    const vertices = [capFixture.first];
    for (const y of capFixture.bandY) {
      if (vertices.at(-1)[1] !== y) vertices.push([vertices.at(-1)[0],y]);
      for (let pass=0;pass<capFixture.passesPerBand;pass++) vertices.push([pass%2===0?capFixture.right:capFixture.left,y]);
    }
    assert.deepEqual([capFixture.imageSize,capFixture.expectedStreamPoints],[128,2048]);`);
replace('    for (const vertex of vertices.slice(1)) { const p = screen(...vertex as [number,number]); await page.mouse.move(p.x,p.y,{steps:twoPoint ? 1 : 20}); }',
`    let prior=vertices[0],requested=0;
    for (const vertex of vertices.slice(1)) {
      const steps=Math.ceil(Math.hypot(vertex[0]-prior[0],vertex[1]-prior[1])/capFixture.maximumStep);
      const p=screen(...vertex as [number,number]);
      await page.mouse.move(p.x,p.y,{steps}); requested+=steps; prior=vertex;
    }
    console.log("[CAP POINTER]",{requested,maximumStep:capFixture.maximumStep,vertices});
    assert(requested>capFixture.expectedStreamPoints,"Diagnostic must request more than the cap");`);
replace('    assert.equal(await importedAsset(page), originalAsset, "The authoritative image must remain unchanged before release");',
`    const preReleaseTrace=await page.evaluate(() => (globalThis as any).__rasterBrushTrace as Array<{kind:string;payload:{phase?:string;xs:number[]}}>);
    assert.equal(preReleaseTrace.filter(row=>row.payload.phase==="stream").length,1,"Exactly one rollover stream must be dispatched before release");
    assert.equal(preReleaseTrace[0]!.payload.xs.length,capFixture.expectedStreamPoints,"Rollover must contain the full cap");
    console.log("[CAP PRE-RELEASE]",preReleaseTrace.map(row=>({kind:row.kind,phase:row.payload.phase,samples:row.payload.xs.length}))); `);
replace('    for (const [x,y] of (twoPoint ? [[24,30],[60,30],[100,30]] : [[24,30],[60,30],[100,30],[100,60],[100,95],[65,95],[30,95]])) assert(!pixel(edited.data,x!,y!).equals(pixel(before.data,x!,y!)), `Brush missed path pixel ${x},${y}`);',
`    const trace=await page.evaluate(() => (globalThis as any).__rasterBrushTrace as Array<{kind:string;payload:{strokeId?:string;phase?:string;xs:number[]};result?:{kind?:string}}>);
    console.log("[CAP RECEIPTS]",trace.map(row=>({kind:row.kind,phase:row.payload.phase,strokeId:row.payload.strokeId,samples:row.payload.xs.length,result:row.result})));
    assert.deepEqual(trace.map(row=>row.payload.phase),["stream","commit"]);
    assert.equal(trace[0]!.payload.strokeId,trace[1]!.payload.strokeId);
    assert.equal(trace[0]!.payload.xs.length,capFixture.expectedStreamPoints);
    assert(trace[1]!.payload.xs.length>0);
    if(process.env.RASTER_CAP_WIRE_PROOF==="1") { const proof=await page.evaluate(() => ({dispatch:(globalThis as any).__rasterDispatch ?? [],wire:(globalThis as any).__rasterWire ?? [],pages:(globalThis as any).__rasterTypedPages ?? []})); const commit=proof.dispatch.find((row:any)=>row.args?.phase==="commit"); assert(commit?.args?.strokeId && !commit.args.gesture,"Commit must carry only strokeId"); const wire=proof.wire.map((row:any)=>JSON.parse(row.wire)).find((row:any)=>row.arguments?.phase==="commit"); assert.equal(wire?.arguments?.strokeId,commit.args.strokeId); assert.equal(wire?.arguments?.gesture,undefined); assert(proof.pages.some((page:any)=>page.token.operation===String(commit.started.operationId)&&page.lane===0),"Commit operation must publish artifact lane"); console.log("[CAP WIRE PROOF]",JSON.stringify({commit:commit.started,strokeId:commit.args.strokeId,pages:proof.pages.filter((page:any)=>page.token.operation===String(commit.started.operationId))},(_,value)=>typeof value==="bigint"?value.toString():value)); }
    for(const [x,y] of capFixture.changed) assert(!pixel(edited.data,x,y).equals(pixel(before.data,x,y)), "Brush missed path pixel "+x+","+y);`);
if(process.env.RASTER_CAP_ARCHIVE==="1"){
  replace('if (process.env.RASTER_BRUSH_ONCE === "1" || process.env.RASTER_BRUSH_VERIFY_ARCHIVE === "1" || process.env.RASTER_BRUSH_SCRUB_COMMIT === "1") {','if (true) {');
  replace('if (process.env.RASTER_BRUSH_SCRUB_COMMIT === "1") { assert.equal(trace.length,4); assert.deepEqual(trace.map(x=>x.payload.phase),["stream","stream","stream","commit"]); assert.equal((trace[3]!.payload as any).commit,true); } else { assert.equal(trace.length,1,"The diagnostic must send one stroke command"); assert.equal(trace[0]!.kind,"edit"); assert.equal(trace[0]!.payload.phase,undefined); assert(trace[0]!.payload.xs.length >= 60); }',
  'assert.deepEqual(trace.map(x=>x.payload.phase),["stream","commit"]);');
}
replace('    const status = await page.locator("[data-semio-os-error], [role=status]:visible, [role=alert]:visible").allTextContents().catch(() => []);',
`    const capTrace=await page.evaluate(() => (globalThis as any).__rasterBrushTrace ?? []).catch(()=>[]);
    console.error("[CAP FAILURE RECEIPTS]",JSON.stringify(capTrace.map((row:any)=>({kind:row.kind,phase:row.payload.phase,strokeId:row.payload.strokeId,samples:row.payload.xs.length,at:row.at,started:row.started,finished:row.finished,result:row.result}))));
    const status = await page.locator("[data-semio-os-error], [role=status]:visible, [role=alert]:visible").allTextContents().catch(() => []);`);
if(process.env.RASTER_CAP_SMALL_BRUSH==="1"){
  replace('  const rasterTrace = (kind, fn, action, payload) => {','  globalThis.__rasterBrushSize = brushSize;\n  const rasterTrace = (kind, fn, action, payload) => {');
  replace("    await surface.and(page.locator('[data-scene-utility=\"paintBrush\"]')).waitFor({ state: \"visible\" });",
`    await surface.and(page.locator('[data-scene-utility="paintBrush"]')).waitFor({ state: "visible" });
    await page.waitForFunction(()=>Number.isFinite((globalThis as any).__rasterBrushSize));
    for(let i=0;i<64;i++){
      const size=await page.evaluate(()=>(globalThis as any).__rasterBrushSize as number);
      if(size<=3)break;
      await page.keyboard.press("[");
      await page.waitForFunction(previous=>(globalThis as any).__rasterBrushSize<previous,size,{timeout:10000});
    }
    const size=await page.evaluate(()=>(globalThis as any).__rasterBrushSize as number);
    console.log("[CAP BRUSH SIZE]",size);assert(size<=3,"Public brush-size shortcut must settle to at most 3");
`);
  source=source.replace('    console.error("[CAP FAILURE RECEIPTS]",JSON.stringify(capTrace.map','    console.error("[CAP FAILURE TYPED PAGES]",JSON.stringify(await page.evaluate(() => (globalThis as any).__rasterTypedPages ?? []).catch(()=>[])));\n    console.error("[CAP FAILURE RECEIPTS]",JSON.stringify(capTrace.map');
}
source=source.replace("payload.gesture ?? \"single\"","payload.strokeId ?? \"single\"");
new Bun.Transpiler({loader:"tsx"}).transformSync(source);
if(process.argv.includes("--check")){console.log("[CAP] anchors verified",fixture);process.exit(0);}
assert(process.argv[2] && !process.argv[2].startsWith("--"),"Pass the managed React address after browser handover");
process.env.RASTER_CHECK_CONTINUOUS_BRUSH="1";
process.env.RASTER_WORKFLOW_IMPORT_SIZE="128";
delete process.env.RASTER_BRUSH_ONCE;
delete process.env.RASTER_BRUSH_VERIFY_ARCHIVE;
delete process.env.RASTER_BRUSH_HISTORY_DIAGNOSTIC;
if(process.env.RASTER_CAP_WIRE_PROOF==="1"){process.env.RASTER_BRUSH_TYPED_TRACE="1";process.env.RASTER_BRUSH_DISPATCH_TRACE="1";}
await plugin({name:"cap-browser-diagnostic",setup(build){
  build.onLoad({filter:/raster-browser-workflow[.]ts$/},()=>{console.log("[CAP] diagnostic workflow loaded");return {contents:source,loader:"ts",resolveDir:dirname(target)};});
}});
await import(target);
