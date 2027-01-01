import { publishBimProofV1 } from "./bim-proof-publication.mjs";
import navigationVectors from "./bim-speed-navigation-vectors.json";
import { Database } from "bun:sqlite";
import rendererVectors from "./bim-speed-renderer-vectors.json";
import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, open, readFile, rm, symlink, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { navigationWitnessV1, bimSpeedModelFingerprintV1, bimSpeedModelsV1, bimSpeedFixtureIdsV1, bimSpeedProofV1, checkBimSpeedReportV1, measured, speedCanMissV1, verifyBimSpeedProofV1 } from "./bim-speed-proof.ts";
import vectors from "./bim-speed-proof-vectors.json";
const cases: Record<string, [number, number]> = { "hover.plan": [24,16], "hover.world": [24,16], "wallPreview.plan": [8,16], "drag.plan": [8,16], "commitWall.plan": [10,100], "commitWall.world": [10,100], "commitDrag.plan": [8,100], "commitDrag.world": [8,100], "changeProperty.plan": [8,100], "changeProperty.world": [8,100], "undo.plan": [4,100], "undo.world": [4,100], "switchStorey.plan": [8,100], "switchStorey.world": [8,100], "switchStorey.section": [8,100] };
const witnesses = (name: string) => { const kind = name.endsWith("Plan") ? "canvas" : "camera"; const before = kind === "canvas" ? 1 : { position:[1,2,3], target:[0,0,0], zoom:1 }; const after = kind === "canvas" ? 2 : { position:[1,2,4], target:[0,0,0], zoom:1 }; return Array.from({length:name.startsWith("zoom") ? 2 : 1}, () => ({kind,before,after,observationsMs:[16.7]})); };
const row = (n: number, target: number) => ({ count: n, withoutVisibleChange: 0, blankFrames: 0, targetMs: target, p95Ms: target, met: true, observationsMs: Array(n).fill(target) });
const report = (model: string) => ({ model, renderer: "ANGLE (Apple, ANGLE Metal Renderer: Apple M1, Unspecified Version)", fixture: { id: bimSpeedFixtureIdsV1[model], before: 2, after: 3, fingerprint: bimSpeedModelsV1[model].fingerprint }, samples: 8, failures: [] as string[], skipped: [] as string[], open: { plan: 1, world: 1 }, actions: { ...Object.fromEntries(Object.entries(cases).map(([k,[n,t]]) => [k,row(n,t)])), "openSchedule.schedule": { count: 1, p95Ms: 1, observationsMs: [1], withoutVisibleChange: 0, blankFrames: 0, targetMs: null, met: null } }, frames: Object.fromEntries(["panPlan", "zoomPlan", "zoomWorld", "orbitWorld"].map(k => [k,{...row(witnesses(k).length,16.7),witnesses:witnesses(k)}])) });
const identity = { candidateSha256: "a".repeat(64), releaseSha256: "b".repeat(64), componentSha256: "c".repeat(64), sourceCut: "d".repeat(64), provenanceSha256: "e".repeat(64), suiteSha256: "1".repeat(64) };
const hash = (x: string) => createHash("sha256").update(x).digest("hex");
test("complete profiles reject gaps, misleading verdicts and precise threshold misses", () => {
  for (const model of ["house", "office", "empty"]) checkBimSpeedReportV1(report(model), model);
  for (const mutation of [(x:any)=>delete x.actions["drag.plan"],(x:any)=>x.failures.push("failed"),(x:any)=>x.actions["drag.plan"].blankFrames++, (x:any)=>x.frames.panPlan.observationsMs[0]=100, (x:any)=>x.actions["drag.plan"].observationsMs[0]=16.04]) { const x=report("house"); mutation(x); expect(()=>checkBimSpeedReportV1(x,"house")).toThrow(); }
  const empty = report("empty");
  empty.actions["hover.plan"].observationsMs.fill(60);
  expect(() => checkBimSpeedReportV1(empty, "empty")).toThrow("Missed action hover.plan");
  for (const vector of vectors.cases) { const sorted=[...vector.samples].sort((a,b)=>a-b); const p=sorted[Math.ceil(sorted.length*.95)-1]!; expect(measured({ count: sorted.length, observationsMs: vector.samples, p95Ms: Math.round(p*10)/10, met: p<=vector.target }, vector.target)).toBe(vector.pass); }
});
test("each navigation direction needs its own matching frame evidence", () => {
  using db = new Database(":memory:");
  const verify = db.query(`WITH samples AS (
    SELECT r.key AS run, s.value, row_number() OVER (PARTITION BY r.key ORDER BY s.value) AS rank,
      count(*) OVER (PARTITION BY r.key) AS count
    FROM json_each(?1) r JOIN json_each(r.value) s
  ), verdicts AS (
    SELECT value <= 16.7 AS passed FROM samples WHERE rank = (count * 95 + 99) / 100
  ) SELECT (SELECT count(*) FROM verdicts WHERE passed) = json_array_length(?1)
    AND (SELECT json_group_array(s.value) FROM json_each(?1) r JOIN json_each(r.value) s) = json(?2) AS accepted`);
  for (const vector of vectors.gestures) {
    const evidence = report("house"), zoom = evidence.frames.zoomPlan;
    const aggregate = vector.aggregate ?? vector.runs.flat();
    Object.assign(zoom, {count: aggregate.length, observationsMs: aggregate, witnesses: zoom.witnesses.map((w, index) => ({...w, observationsMs: vector.runs[index]}))});
    const sorted = [...aggregate].sort((a,b) => a-b);
    zoom.p95Ms = sorted[Math.ceil(sorted.length * .95) - 1];
    expect(Boolean((verify.get(JSON.stringify(vector.runs), JSON.stringify(aggregate)) as { accepted: number }).accepted), vector.name).toBe(vector.accepted);
    const check = () => checkBimSpeedReportV1(evidence, "house");
    if (vector.accepted) expect(check, vector.name).not.toThrow();
    else expect(check, vector.name).toThrow("navigation");
  }
});
test("schedule evidence needs an independently checkable displayed sample", () => {
  using db=new Database(":memory:");
  const rounded=db.query("select round(?1,1) as value");
  for (const [sample, p95, accepted] of [[12.34,12.3,true],[12.34,0,false],[12.34,12.4,false]] as const) {
    const evidence=report("house");
    evidence.actions["openSchedule.schedule"]=Object.assign(evidence.actions["openSchedule.schedule"],{
      observationsMs:[sample],p95Ms:p95,withoutVisibleChange:0,blankFrames:0,targetMs:null,met:null,
    });
    expect((rounded.get(sample) as {value:number}).value===p95).toBe(accepted);
    const verify=()=>checkBimSpeedReportV1(evidence,"house");
    if(accepted)expect(verify).not.toThrow();
    else expect(verify).toThrow("Invalid schedule observation");
  }
  const sample=report("house");
  sample.actions["openSchedule.schedule"].observationsMs=[];
  expect(()=>checkBimSpeedReportV1(sample,"house")).toThrow("Invalid schedule observation");
  const empty=report("empty");
  delete (empty.actions as Partial<typeof empty.actions>)["openSchedule.schedule"];
  expect(()=>checkBimSpeedReportV1(empty,"empty")).toThrow("Missing schedule observation");
  empty.skipped.push("schedule: no schedule offers Show");
  expect(()=>checkBimSpeedReportV1(empty,"empty")).not.toThrow();
});

test("each drag commit surface requires all eight observations", () => {
  for (const action of ["commitDrag.plan", "commitDrag.world"]) for (const count of [1, 7]) {
    const sample = report("house");
    sample.actions[action] = row(count, 100);
    expect(() => checkBimSpeedReportV1(sample, "house")).toThrow("Incomplete action " + action);
  }
});
test("an empty model may miss only an unhit hover and unavailable storey or schedule", () => {
  for (const vector of vectors.missing) {
    expect(speedCanMissV1(vector.model, vector.action)).toBe(vector.allowed);
    const sample = report(vector.model);
    const [count, target] = cases[vector.action]!;
    sample.actions[vector.action] = { ...row(0, target), withoutVisibleChange: count, p95Ms: null, met: null } as any;
    if (vector.allowed) expect(() => checkBimSpeedReportV1(sample, vector.model)).not.toThrow();
    else expect(() => checkBimSpeedReportV1(sample, vector.model)).toThrow("Missed action " + vector.action);
  }
  for (const [action, [count, target]] of Object.entries(cases)) {
    if (speedCanMissV1("empty", action)) continue;
    for (const visible of [0, count - 1]) {
      const sample = report("empty");
      sample.actions[action] = { ...row(visible, target), withoutVisibleChange: count - visible, p95Ms: visible ? target : null, met: visible ? true : null } as any;
      expect(() => checkBimSpeedReportV1(sample, "empty")).toThrow("Missed action " + action);
    }
  }
  const empty = report("empty");
  empty.skipped.push("schedule: no schedule offers Show", "switchStorey: the plan never changed");
  expect(() => checkBimSpeedReportV1(empty, "empty")).not.toThrow();
  empty.skipped.push("commitWall: the plan never changed");
  expect(() => checkBimSpeedReportV1(empty, "empty")).toThrow("Failed or skipped speed operation");
});
test("proof checks identity, canonical bytes and every report hash", async () => {
  const root=join(dirname(fileURLToPath(import.meta.url)),"🗑️generated"); await mkdir(root,{recursive:true}); const dir=await mkdtemp(join(root,"speed-proof-"));
  try { const hashes: Record<string,string>={}; for(const model of ["house","office","empty"]) {const text=JSON.stringify(report(model)); hashes[model]=hash(text); await writeFile(join(dir,model+".json"),text); } const bytes=Buffer.from(JSON.stringify(bimSpeedProofV1(identity,hashes),null,2)+"\n"); await verifyBimSpeedProofV1(bytes,identity,dir); await expect(verifyBimSpeedProofV1(bytes,{...identity, sourceCut:"f".repeat(64)},dir)).rejects.toThrow(); await expect(verifyBimSpeedProofV1(bytes,{...identity, suiteSha256:"2".repeat(64)},dir)).rejects.toThrow("Speed proof identity differs: suiteSha256"); await expect(verifyBimSpeedProofV1(Buffer.from(bytes.toString()+" "),identity,dir)).rejects.toThrow(); await writeFile(join(dir,"house.json"),"{}"); await expect(verifyBimSpeedProofV1(bytes,identity,dir)).rejects.toThrow(); } finally { await rm(dir,{recursive:true,force:true}); }
});

test("rejects a wrong fixture and a reused commit sequence", () => {
  const office = report("office");
  expect(() => checkBimSpeedReportV1(office, "office")).not.toThrow();
  const wrong = { ...office, fixture: { ...office.fixture, fingerprint: bimSpeedModelsV1.house.fingerprint } };
  expect(() => checkBimSpeedReportV1(wrong, "office")).toThrow("Wrong native BIM model for speed evidence");
  for (const fixture of [{ id: "house", before: 2, after: 3 }, { id: "office", before: 3, after: 3 }, { id: "office", before: 2, after: "3" }]) {
    expect(() => checkBimSpeedReportV1({ ...office, fixture }, "office")).toThrow("Missing exact applied speed fixture");
  }
});

test("matches independent native figure fingerprints and rejects cross-model and axis swaps", async () => {
  const root = new URL("../../../../../../../", import.meta.url);
  const house = JSON.parse((await readFile(new URL(bimSpeedModelsV1.house.asset!, root))).toString("utf8"));
  const office = JSON.parse((await readFile(new URL(bimSpeedModelsV1.office.asset!, root))).toString("utf8"));
  expect(bimSpeedModelFingerprintV1(house, "house")).toBe(bimSpeedModelsV1.house.fingerprint);
  expect(bimSpeedModelFingerprintV1(office, "office")).toBe(bimSpeedModelsV1.office.fingerprint);
  expect(bimSpeedModelFingerprintV1(office, "house")).not.toBe(bimSpeedModelsV1.house.fingerprint);
  house.walls["w-b-south"].axis.Line.end.x += .01;
  expect(bimSpeedModelFingerprintV1(house, "house")).not.toBe(bimSpeedModelsV1.house.fingerprint);
  const empty = { schema: "s.bim.model@1", project: { name: "Untitled" }, storeys: { ground: {} } };
  expect(bimSpeedModelFingerprintV1(empty, "empty")).toBe(bimSpeedModelsV1.empty.fingerprint);
  expect(bimSpeedModelFingerprintV1({ ...empty, walls: office.walls }, "empty")).not.toBe(bimSpeedModelsV1.empty.fingerprint);
});

test("speed proof requires a reported hardware renderer", () => {
  using db = new Database(":memory:");
  const oracle = db.query("SELECT CASE WHEN ?1 IS NULL OR length(trim(?1)) = 0 OR lower(trim(?1)) IN ('unknown', 'webkit webgl') OR lower(?1) LIKE '%swiftshader%' OR lower(?1) LIKE '%llvmpipe%' OR lower(?1) LIKE '%softpipe%' OR lower(?1) LIKE '%basic render%' OR lower(?1) LIKE '%warp%' OR lower(?1) LIKE '%software rasterizer%' THEN 0 ELSE 1 END AS hardware");
  for (const vector of rendererVectors) {
    expect(Boolean((oracle.get(vector.renderer) as {hardware:number}).hardware)).toBe(vector.hardware);
    const sample = { ...report("house"), renderer: vector.renderer };
    if (vector.hardware) expect(() => checkBimSpeedReportV1(sample, "house")).not.toThrow();
    else expect(() => checkBimSpeedReportV1(sample, "house")).toThrow("hardware renderer");
  }
});

test("navigation requires actual view changes on every measured leg", () => {
  using db = new Database(":memory:");
  const oracle = db.query("SELECT coalesce(?1 AND ?2 <> ?3, 0) AS pass");
  for (const v of navigationVectors) {
    const valid = v.kind === "canvas" ? Number.isSafeInteger(v.before) && Number.isSafeInteger(v.after) : [v.before,v.after].every((x:any) => Array.isArray(x?.position) && x.position.length === 3 && Array.isArray(x?.target) && x.target.length === 3 && typeof x.zoom === "number" && x.zoom > 0);
    expect(Boolean((oracle.get(Number(valid), JSON.stringify(v.before), JSON.stringify(v.after)) as {pass:number}).pass)).toBe(v.pass);
    expect(navigationWitnessV1(v.kind, v.before, v.after)).toBe(v.pass);
  }
  const missing = report("house");
  delete (missing.frames.panPlan as any).witnesses;
  expect(() => checkBimSpeedReportV1(missing, "house")).toThrow("navigation witness");
});

test("speed proof publication rechecks every report under the live scope",async()=>{
 const root=join(import.meta.dirname,"🗑️generated");await mkdir(root,{recursive:true});const dir=await mkdtemp(join(root,"sp-")),path=join(dir,"proof.json"),signal=new AbortController().signal;
 try {
  const hashes:Record<string,string>={};for(const model of ["house","office","empty"]){const text=JSON.stringify(report(model));hashes[model]=hash(text);await writeFile(join(dir,model+".json"),text);}
  const bytes=Buffer.from(JSON.stringify(bimSpeedProofV1(identity,hashes),null,2)+"\n");let active=true,checks=0;
  const verify=async()=>{expect(active).toBe(true);checks++;await verifyBimSpeedProofV1(bytes,identity,dir);};
  const withdraw=await publishBimProofV1(path,bytes,verify,signal);expect(checks).toBe(2);active=false;await withdraw();
  await expect(readFile(path)).rejects.toHaveProperty("code","ENOENT");active=true;checks=0;
  await expect(publishBimProofV1(path,bytes,async()=>{if(++checks===2)await writeFile(join(dir,"house.json"),"{}");await verifyBimSpeedProofV1(bytes,identity,dir);},signal)).rejects.toThrow("Speed report digest differs");
  await expect(readFile(path)).rejects.toHaveProperty("code","ENOENT");
 }finally{await rm(dir,{recursive:true,force:true});}
});

test("speed evidence refuses symbolic, oversized and cancelled report reads",async()=>{
 const root=join(import.meta.dirname,"🗑️generated");await mkdir(root,{recursive:true});const dir=await mkdtemp(join(root,"sr-"));
 try {
  const hashes:Record<string,string>={};for(const model of ["house","office","empty"]){const text=JSON.stringify(report(model));hashes[model]=hash(text);await writeFile(join(dir,model+".json"),text);}
  const proof=Buffer.from(JSON.stringify(bimSpeedProofV1(identity,hashes),null,2)+"\n");
  const house=join(dir,"house.json"),other=join(dir,"other.json"),original=await readFile(house);
  await writeFile(other,original);await rm(house);await symlink(other,house,"file");
  await expect(verifyBimSpeedProofV1(proof,identity,dir)).rejects.toThrow(/physical|symbolic/i);
  await rm(house);const file=await open(house,"wx");await file.truncate(16*1024*1024+1);await file.close();
  await expect(verifyBimSpeedProofV1(proof,identity,dir)).rejects.toThrow(/bounded|size/i);
  const abort=new AbortController();abort.abort();await expect(verifyBimSpeedProofV1(proof,identity,dir,abort.signal)).rejects.toThrow();
 }finally{await rm(dir,{recursive:true,force:true});}
});
