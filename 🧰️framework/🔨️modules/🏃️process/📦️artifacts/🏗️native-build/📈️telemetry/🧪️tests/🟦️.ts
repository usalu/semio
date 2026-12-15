import {hermeticScratchRootV1} from "../../../../🧪️testing/🧰️toolchain/🧼️hermetic/🟦️.ts";
import {registerBuildTestLawV1} from "../../../../🧪️testing/📥️invocation/🟦️.ts";
import {scriptCompilerAdmissionControlV1} from "../../../../🏗️build/🎟️capacity/🟦️.ts";
import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { mkdtempSync, readdirSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import fixture from "./🧫️fixtures/🔣️.json" with { type: "json" };
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import type { UnitRecordV1 } from "../../🎟️admission/🟦️.ts";
import { buildThroughBrokerV1, tinyCargoWorkspaceV1 } from "../../🧪️tests/🦀️cargo/🟦️.ts";
import { cpuPercentV1, criticalPathV1, idleWindowsV1, memoryCountersV1, readTimelineV1, relinkFanOutV1, renderBuildReportV1, startTimelineV1, type TimelineRowV1 } from "../🟦️.ts";

const artifacts = resolve(hermeticScratchRootV1("native-build")!);
const ajv = new Ajv({ strict: true, allowUnionTypes: true }).addSchema(schema);

/** 🔮️ The critical chain Cargo's own `--timings` report implies: every unit's unblocker is the unit whose `unblocked_units` (full) or `unblocked_rmeta_units` lists it. */
function cargoTimingsChain(html: string): { readonly names: readonly string[]; readonly lengthMs: number } {
  const units = JSON.parse(/UNIT_DATA = (\[[\s\S]*?\n\]);/u.exec(html)![1]!) as { i: number; name: string; start: number; duration: number; unblocked_units: number[]; unblocked_rmeta_units: number[]; sections?: [string, { end: number }][] }[];
  const unblocker = new Map<number, { unit: (typeof units)[number]; at: number }>();
  for (const unit of units) {
    const rmeta = unit.start + (unit.sections?.find(([name]) => name === "frontend")?.[1].end ?? unit.duration);
    for (const [targets, at] of [[unit.unblocked_units, unit.start + unit.duration], [unit.unblocked_rmeta_units, rmeta]] as const) for (const index of targets) if (!unblocker.has(index) || unblocker.get(index)!.at < at) unblocker.set(index, { unit, at });
  }
  const names: string[] = [];
  let current: (typeof units)[number] | undefined = [...units].sort((left, right) => right.start + right.duration - left.start - left.duration)[0];
  const last = current!;
  let first = current!;
  for (; current; current = unblocker.get(current.i)?.unit) { names.unshift(current.name); first = current; }
  return { names, lengthMs: Math.round((last.start + last.duration - first.start) * 1000) };
}

test("timeline rows are schema-first and agree with Ajv", () => {
  const validate = ajv.getSchema(`${schema.$id}#/definitions/TimelineRowV1`)!;
  for (const row of fixture.timeline.valid) expect(validate(row), JSON.stringify(validate.errors)).toBe(true);
  for (const row of fixture.timeline.invalid) expect(validate(row)).toBe(false);
});

registerBuildTestLawV1("machine CPU utilisation follows the vectors and the platform memory counters are readable","sdk-fence", async original => {
  const control=scriptCompilerAdmissionControlV1(original,"telemetry:memory",0);
  for (const row of fixture.cpu) expect(cpuPercentV1(row.previous, row.next)).toBe(row.percent);
  const memory = await memoryCountersV1(control);
  if (process.platform === "darwin" || process.platform === "linux") { expect(memory.availableBytes).toBeGreaterThan(0); expect(memory.swappedOutBytes).not.toBeNull(); }
});

test("the critical path walks unblockers through rmeta, full and build-script edges; remaining paths follow the vectors", () => {
  const critical = criticalPathV1(fixture.critical.units as UnitRecordV1[], fixture.critical.runs);
  expect(critical.segments.map(({ id, edge, readyMs, startMs, endMs }) => ({ id, edge, readyMs, startMs, endMs }))).toEqual(fixture.critical.segments as never);
  expect(Object.fromEntries(critical.remainingMs)).toEqual(fixture.critical.remainingMs);
  const validate = ajv.getSchema(`${schema.$id}#/definitions/CriticalSegmentV1`)!;
  for (const segment of critical.segments) expect(validate(segment), JSON.stringify(validate.errors)).toBe(true);
});

test("idle windows carry their dominant cause; relink fan-out counts every component closure", () => {
  expect(idleWindowsV1(fixture.idle.rows as TimelineRowV1[])).toEqual(fixture.idle.windows as never);
  expect(relinkFanOutV1(fixture.critical.units as UnitRecordV1[])).toEqual(fixture.fanOut);
});

registerBuildTestLawV1("the report renders every section and the timeline sampler writes schema-valid rows","sdk-fence", async original => {
  const control=scriptCompilerAdmissionControlV1(original,"telemetry:timeline",0);
  const critical = criticalPathV1(fixture.critical.units as UnitRecordV1[], fixture.critical.runs);
  const report = renderBuildReportV1({ title: "Release build law", startedMs: 0, endedMs: 600, timeline: fixture.idle.rows as TimelineRowV1[], units: fixture.critical.units as UnitRecordV1[], runs: fixture.critical.runs, stages: [{ component: "k", stage: "stage", readyMs: 500, startMs: 500, endMs: 550, ok: true }], passes: [{ id: "pass-0", manifest: "/w/Cargo.toml", profile: "p", target: "host", startMs: 0, endMs: 500, exit: 0, failed: [] }], critical });
  for (const heading of fixture.report.headings) expect(report).toContain(heading);
  const path = join(mkdtempSync(join(artifacts, "t-")), "timeline.jsonl"), sampler = startTimelineV1({ control,path, intervalMs: 50, counters: () => ({ rustcRunning: 0, admissionWaiting: 0, rustcRssBytes: 0, frozen: false, tokensHeld: 0, stagesRunning: 0, stagesWaiting: 0 }) });
  await Bun.sleep(400);
  const rows = await sampler.stop();
  expect(rows.length).toBeGreaterThanOrEqual(2);
  expect(readTimelineV1(path)).toEqual(rows as TimelineRowV1[]);
});

test("the critical path recomputed from the wrapper's unit graph matches the chain in Cargo's own --timings report", async () => {
  const manifest = tinyCargoWorkspaceV1(mkdtempSync(join(artifacts, "w-")), fixture.timings.crates);
  const build = await buildThroughBrokerV1({ manifest, tokens: fixture.timings.tokens, physicalBytes: fixture.timings.physicalGiB * 1024 ** 3, extraArgs: ["--timings"] });
  expect(build.exit).toBe(0);
  const reports = join(build.targetDirectory, "cargo-timings"), html = readFileSync(join(reports, readdirSync(reports).find((name) => /^cargo-timing-.+\.html$/u.test(name))!), "utf8");
  const oracle = cargoTimingsChain(html), critical = criticalPathV1(build.units, build.runs), byArtifact = new Map(build.units.map((unit) => [unit.artifact, unit]));
  const ours = critical.segments.map((segment) => byArtifact.get(segment.id)!.crate), lengthMs = critical.segments.at(-1)!.endMs - critical.segments[0]!.startMs;
  expect(ours).toEqual([...oracle.names]);
  expect(Math.abs(lengthMs - oracle.lengthMs)).toBeLessThanOrEqual(Math.max(fixture.timings.toleranceMs, fixture.timings.toleranceFraction * oracle.lengthMs));
  console.log(`[telemetry] critical chain ${ours.join(" → ")}: ours ${lengthMs} ms, cargo --timings ${oracle.lengthMs} ms`);
}, 600_000);


test("critical telemetry records inferred, ambiguous and missing producer evidence",()=>{
 const rows=JSON.parse(readFileSync(new URL("./🧫️fixtures/critical-evidence.json",import.meta.url),"utf8")),unit=(row:any)=>({key:row.crate,profile:"p",target:"host",version:"1",crateTypes:["lib"],primary:false,buildScriptOutDir:null,predictedBytes:0,requestMs:row.startMs,admittedMs:row.startMs,peakRssBytes:0,userMs:0,sysMs:0,exit:0,...row}),units=rows.units.map(unit),result=criticalPathV1(units,[]),validate=ajv.getSchema(`${schema.$id}#/definitions/CriticalSegmentV1`)!;
 using db=new Database(":memory:");db.run("create table edges (producer text, consumer text)");for(const edge of rows.oracleEdges)db.run("insert into edges values (?,?)",[edge.producer,edge.consumer]);const oracle=db.query("with recursive chain(id,n) as (select ?1,0 union all select edges.producer,chain.n+1 from chain join edges on edges.consumer=chain.id) select id from chain order by n desc").all(rows.expected.ids.at(-1)).map((row:any)=>row.id);expect(result.segments.map(x=>x.id)).toEqual(oracle);expect(result.segments.map(x=>x.id)).toEqual(rows.expected.ids);expect(result.segments.map(x=>x.evidence)).toEqual(rows.expected.evidence);expect(result.coverage).toEqual(rows.expected.coverage);expect(ajv.getSchema(`${schema.$id}#/definitions/CriticalCoverageV1`)!(result.coverage)).toBe(true);for(const row of result.segments)expect(validate(row),JSON.stringify(validate.errors)).toBe(true);
 const report=renderBuildReportV1({title:"Evidence",startedMs:0,endedMs:20,timeline:[],units,runs:[],stages:[],passes:[],critical:result});expect(report).toContain("0 exact, 1 owner-inferred, 0 missing");const exact=criticalPathV1([units[0],{...units[1],dependencies:[{artifacts:[units[0].artifact],edge:"rmeta"}]}],[]);expect(exact.coverage.exact).toBe(1);const ambiguous=criticalPathV1([units[0],{...units[0],artifact:"/build/a/out/foo-another"},units[1]],[]);expect(ambiguous.coverage.missing).toBe(1);expect(ambiguous.segments).toHaveLength(1);expect(ambiguous.segments[0]!.edge).toBe("unknown");const missingRun=criticalPathV1([{...units[1],dependencies:[],buildScriptOutDir:"/missing"}],[]);expect(missingRun.coverage.missingRuns).toBe(1);expect(missingRun.segments[0]!.edge).toBe("unknown");const otherPass=criticalPathV1([{...units[0],pass:"other"},units[1]],[]);expect(otherPass.coverage.missing).toBe(1);const late=criticalPathV1([{...units[0],endMs:30,rmetaMs:25},units[1]],[]);expect(late.coverage.missing).toBe(1);
});


test("build-script timing selects the latest prior compile within its pass",()=>{
 const base={key:"k",profile:"p",target:"host",crate:"build_script_build",package:"pkg",version:"1",crateTypes:["bin"],primary:false,dependencies:[],buildScriptOutDir:null,predictedBytes:0,requestMs:0,admittedMs:0,startMs:0,rmetaMs:null,peakRssBytes:0,userMs:0,sysMs:0,exit:0};const rows=[{...base,artifact:"/earlier",pass:"p",endMs:5},{...base,artifact:"/chosen",pass:"p",endMs:8},{...base,artifact:"/late",pass:"p",endMs:20},{...base,artifact:"/other",pass:"other",endMs:9}],path=criticalPathV1(rows,[{pass:"p",package:"pkg",outDir:"/out",endMs:10}]);expect(path.segments.map(x=>x.id)).toEqual(["/late"]);const withoutLate=criticalPathV1(rows.filter(x=>x.artifact!=="/late"),[{pass:"p",package:"pkg",outDir:"/out",endMs:10}]);expect(withoutLate.segments.map(x=>x.id)).toEqual(["/chosen","run:/out"]);
});
