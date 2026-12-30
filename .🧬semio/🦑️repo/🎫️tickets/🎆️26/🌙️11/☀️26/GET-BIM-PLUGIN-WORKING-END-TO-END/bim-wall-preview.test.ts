import { expect,test } from "bun:test";
import { Vector3 } from "three";
import vectors from "./bim-wall-preview-vectors.json";
import { checkWallPreviewV1, nativeGroundWallAxesV1, wallSegmentsV1 } from "./bim-wall-preview.ts";
import { parseGapOptions } from "./bim-acceptance-gaps.ts";
import { argumentsV1, scenarioEnvironmentV1 } from "./bim-acceptance-runner.mjs";

const segment=(x:number)=>JSON.stringify([{kind:"segment",from:[0,0,0],to:[x,0,0]}]);
const fixture=(mode:string)=>{
 let moves=0,wall=4,committed=false,undone=false;
 return {ports:{count:async()=>wall,read:async()=>mode==="missing"?null:mode==="stale"?segment(1):moves===0?null:segment(moves),anchor:async()=>{},move:async()=>{moves++;if(mode==="early")wall++;},commit:async()=>{committed=true;wall++;},undo:async()=>{undone=true;wall--;},wait:async()=>{}},state:()=>({committed,undone})};
};
for(const mode of ["pass","missing","stale","early"]){test(`semantic preview ${mode}`,async()=>{const f=fixture(mode);if(mode==="pass"){await checkWallPreviewV1(f.ports);expect(f.state()).toEqual({committed:true,undone:true});}else{await expect(checkWallPreviewV1(f.ports)).rejects.toThrow();expect(f.state().committed).toBe(false);}});}


test("refuses malformed, nonfinite and degenerate preview segments",()=>{
 for(const row of [null,"bad",JSON.stringify([{kind:"point",position:[1,2,3]}]),JSON.stringify([{kind:"segment",from:[0,0,0],to:[0,0,0]}]),JSON.stringify([{kind:"segment",from:[0,0,0],to:[null,1,2]}])])expect(wallSegmentsV1(row)).toEqual([]);
});

test("semantic preview is explicitly selectable and excluded by default",()=>{
 const env={BIM_SMOKE_URL:"http://localhost:6307",BIM_SMOKE_OUTPUT_DIR:"/tmp/output"};
 expect(parseGapOptions([],env).checks.some(row=>row.id==="wall-semantic-preview")).toBe(false);
 expect(parseGapOptions([], {...env,BIM_SMOKE_GROUP:"gaps-editing",BIM_SMOKE_CHECKS:"wall-semantic-preview"}).checks.map(row=>row.id)).toEqual(["wall-semantic-preview"]);
 const args=["--source-root","/tmp/source","--provenance","/tmp/provenance","--component-sha256","a".repeat(64),"--source","source/file"];
 expect(argumentsV1(args).scenarios.some((row:{name:string})=>row.name==="wall-semantic-preview")).toBe(false);
 const scenario=argumentsV1([...args,"--scenario","wall-semantic-preview"]).scenarios[0];
 expect(scenarioEnvironmentV1({},"a".repeat(64),scenario).BIM_SMOKE_CHECKS).toBe("wall-semantic-preview");
});


test("semantic segment vectors",()=>{for(const row of vectors.cases)expect(wallSegmentsV1(JSON.stringify(row.items)).length>0).toBe(row.valid);});


test("held wall segments share an anchor while the other endpoint moves", async () => {
 const vectors = await Bun.file(new URL("./bim-preview-anchor-vectors.json", import.meta.url)).json();
 for (const row of vectors.cases) {
  const points = [row.first, row.second].map((segment: number[][]) => segment.map(point => new Vector3(...point)));
  const oracle = [0,1].some(a => [0,1].some(b => points[0][a].distanceTo(points[1][b]) <= vectors.tolerance && points[0][1-a].distanceTo(points[1][1-b]) > vectors.tolerance));
  expect(oracle).toBe(row.valid);
  let step = 0, count = 4, committed = false;
  const json = (segment: number[][]) => JSON.stringify([{kind:"segment",from:segment[0],to:segment[1]}]);
  const ports = { count:async()=>count, read:async()=>step===0?null:json(step===1?row.first:row.second), anchor:async()=>{}, move:async()=>{step++;}, commit:async()=>{committed=true;count++;}, undo:async()=>{count--;}, wait:async()=>{} };
  if (row.valid) { await checkWallPreviewV1(ports); expect(committed).toBe(true); }
  else { await expect(checkWallPreviewV1(ports)).rejects.toThrow(); expect(committed).toBe(false); }
 }
});


test("a stale band with unrelated moving guide segments cannot pass", async () => {
 let step = 0, count = 4, committed = false;
 const band={kind:"segment",from:[0,0,0],to:[1,0,0]};
 const guide=(x:number)=>({kind:"segment",from:[x,10,0],to:[x+1,10,0]});
 const ports={count:async()=>count,read:async()=>JSON.stringify(step===0?[]:[band,guide(step*10)]),anchor:async()=>{},move:async()=>{step++;},commit:async()=>{committed=true;count++;},undo:async()=>{count--;},wait:async()=>{}};
 await expect(checkWallPreviewV1(ports)).rejects.toThrow();
 expect(committed).toBe(false);
 expect(wallSegmentsV1(JSON.stringify([{kind:"segment",from:[0,0,0],to:[0.0000001,0,0]}]))).toEqual([]);
});

test("the moving preview must be the committed wall and undo must restore the wall inventory", async () => {
 const vectors = await Bun.file(new URL("./bim-preview-commit-vectors.json", import.meta.url)).json();
 const json = (segment: number[][]) => JSON.stringify([{kind:"segment",from:segment[0],to:segment[1]}]);
 const existing = new Map([["existing", [[1,1,3],[2,1,3]] as const]]);
 for (const row of vectors.cases) {
  const [a,b] = vectors.second.map((point: number[]) => new Vector3(...point));
  const [c,d] = row.axis.map((point: number[]) => new Vector3(...point));
  const oracle = (a.distanceTo(c) <= vectors.tolerance && b.distanceTo(d) <= vectors.tolerance) || (a.distanceTo(d) <= vectors.tolerance && b.distanceTo(c) <= vectors.tolerance);
  expect(oracle).toBe(row.matches);
  let step = 0, count = 1, walls = existing;
  const ports = {
   count:async()=>count, read:async()=>step===0?null:json(step===1?vectors.first:vectors.second),
   walls:async()=>walls, anchor:async()=>{}, move:async()=>{step++;},
   commit:async()=>{count++;walls=new Map([...existing,["new", row.axis]]);},
   undo:async()=>{count--;walls=existing;}, wait:async()=>{},
  };
  if (row.matches) await checkWallPreviewV1(ports);
  else await expect(checkWallPreviewV1(ports)).rejects.toThrow("Committed wall axis");
  expect(walls).toBe(existing);
 }
});

test("native acceptance house axes use World coordinates and the ground datum", async () => {
 const { projection, tolerance } = await Bun.file(new URL("./bim-preview-commit-vectors.json", import.meta.url)).json();
 const xy = ([x,y]: number[]) => ({x,y});
 const model = {
  buildings:{building:{site:"site",origin:projection.origin,rotation:projection.rotation,elevation:projection.buildingElevation}},
  sites:{site:{elevation:projection.siteElevation}}, storeys:{ground:{building:"building",level:0},top:{building:"building",level:1}},
  walls:{wall:{storey:"ground",axis:{Line:{start:xy(projection.local[0]),end:xy(projection.local[1])}}}},
 };
 const translation = new Vector3(projection.origin.x,projection.origin.y,projection.buildingElevation+projection.siteElevation+0.02);
 const axes = nativeGroundWallAxesV1(model);
 for (const [index,[x,y]] of projection.local.entries()) {
  const expected = new Vector3(...projection.world[index]);
  const oracle = new Vector3(x,y,0).applyAxisAngle(new Vector3(0,0,1),projection.rotation).add(translation);
  expect(oracle.distanceTo(expected)).toBeLessThan(tolerance);
  expect(new Vector3(...axes.get("wall")![index]!).distanceTo(expected)).toBeLessThan(tolerance);
 }
 expect(()=>nativeGroundWallAxesV1({...model,walls:{wall:{...model.walls.wall,storey:"top"}}})).toThrow("ground");
 expect(()=>nativeGroundWallAxesV1({...model,buildings:{building:{...model.buildings.building,origin:{x:10000,y:0}}}})).toThrow("scene origin");
});

test("a placement with no new wall does not undo an earlier edit", async () => {
 const f = fixture("pass");
 await expect(checkWallPreviewV1({...f.ports,commit:async()=>{}})).rejects.toThrow("exactly one wall");
 expect(f.state().undone).toBe(false);
});
