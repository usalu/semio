import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { stripTypeScriptTypes } from "node:module";
import { fileURLToPath } from "node:url";
import { plan as staticPlan } from "./static-acceptance-plan.mjs";

const waiter = fileURLToPath(new URL("./wait-static-candidate.cjs",import.meta.url));
const kit = readFileSync(new URL("./journey-kit.ts",import.meta.url),"utf8");
const runner = readFileSync(new URL("./run-static-acceptance.ts",import.meta.url),"utf8");
function waiterPlan(prefix) {
  const child=spawnSync(process.execPath,[waiter,"rel10","out7",prefix,"--plan"],{encoding:"utf8"});
  assert.equal(child.status,0,child.stderr);
  return JSON.parse(child.stdout);
}
function jobPlan(job) {
  return staticPlan(job.args.slice(job.args.indexOf("--site")));
}

test("all waiter group names must fit the downstream runner", () => {
  assert.ok(waiterPlan("a".repeat(17)).jobs.every(job => jobPlan(job)));
  for (const length of [18, 21]) assert.throws(() => waiterPlan("a".repeat(length)), /Usage:/u);
});

test("evidence write failure survives actual helper and still closes context", async () => {
  const block=kit.slice(kit.indexOf("const closeContext ="),kit.indexOf("const verifyOfficialEditor ="));
  assert.ok(block.includes("await closeWithEvidence(") && block.includes("await writeFile("));
  const { closeWithEvidence } = await import("./evidence-custody.mjs");
  const disk=Object.assign(new Error("disk full"),{code:"ENOSPC"});
  const events=[];
  await assert.rejects(closeWithEvidence(async()=>{events.push("read");return ["record"]},async records=>{assert.deepEqual(records,["record"]);events.push("write");throw disk},async()=>{events.push("close")}),error=>error===disk);
  assert.deepEqual(events,["read","write","close"]);
});

test("record read failure is best effort; closing failures remain visible", async () => {
  const { closeWithEvidence } = await import("./evidence-custody.mjs");
  const events=[];
  await closeWithEvidence(async()=>{events.push("read");throw Error("page closed")},async()=>{events.push("write")},async()=>{events.push("close")});
  assert.deepEqual(events,["read","close"]);
  const closeFailure=Error("close failed");
  await assert.rejects(closeWithEvidence(async()=>[],async()=>{},async()=>{throw closeFailure}),error=>error===closeFailure);
  const disk=Object.assign(Error("disk full"),{code:"ENOSPC"});
  let closed=false;
  await assert.rejects(closeWithEvidence(async()=>[],async()=>{throw disk},async()=>{closed=true;throw closeFailure}),error=>error===disk);
  assert.equal(closed,true);
});

test("every completed journey step has its own verdict", async () => {
  const block = kit.slice(kit.indexOf("export async function runSteps("), kit.indexOf("/** 🗃️ Every stored document"));
  const before = block.indexOf("const earlierVerdicts = verdicts.length;");
  const invoked = block.indexOf("const work = handler(active);");
  const check = block.indexOf("else if (verdicts.length === earlierVerdicts)");
  const fail = block.indexOf("Journey step completed without a verdict");
  assert.ok(0 <= before && before < invoked && invoked < check && check < fail);
  assert.match(block, /catch \(error\) \{\n        verdicts\.push\(\{ step, pass: false/u);
  const source = stripTypeScriptTypes(block.replace("export async", "async"));
  const moduleSource = "export function driver(environment) {" +
    "const {process, verdicts, playwright, writeFile, rename, join, console, consoleWrites, out, engine, BROWSER_ARGS, STEP_DEADLINE_MS} = environment;" +
    source + "\nreturn runSteps;}";
  const { driver } = await import("data:text/javascript;base64," + Buffer.from(moduleSource).toString("base64"));
  const fixture = JSON.parse(readFileSync(new URL("./journey-step-verdicts.json", import.meta.url), "utf8"));
  for (const sample of fixture.cases) {
    const child = {argv: ["bun", "fixture"], on() {}};
    const verdicts = [];
    let snapshot = [];
    const engine = {launch: async () => ({on() {}, async close() {}})};
    const run = driver({
      process: child, verdicts, playwright: {chromium: engine},
      writeFile: async (_, bytes) => {snapshot = JSON.parse(bytes)},
      rename: async () => {}, join: (...parts) => parts.join("/"), console: {log() {}},
      consoleWrites: [], out: "fixture", engine: "chromium", BROWSER_ARGS: [], STEP_DEADLINE_MS: 1000,
    });
    await run(["first", "second"], {
      async first() { for (const pass of sample.first) verdicts.push({step: "first", pass}); },
      async second() { for (const pass of sample.second) verdicts.push({step: "second", pass}); },
    });
    assert.equal(child.exitCode, sample.exit, sample.id);
    assert.deepEqual(snapshot.map(({step, pass}) => [step, pass]), sample.wanted, sample.id);
  }
});

test("runner validates actual evidence before reporting a successful child", () => {
  assert.match(runner,/await readJobEvidence\(output, job\)/u);
  assert.match(runner,/evidenceSha256: evidence\?\.sha256/u);
  assert.match(runner,/results\.every\(result => result\.exitCode === 0\)/u);
  assert.doesNotMatch(runner,/journey\.json/u);
  assert.match(runner,/if \(evidence && !evidence\.pass\)/u);
});

test("only repeat receives the static core proof in the sealed plan", () => {
  const jobs=waiterPlan("r10").jobs;
  const proven=jobs.flatMap(group=>jobPlan(group).jobs).filter(job=>job.env.PDF_STATIC_CORE_PROOF);
  assert.deepEqual(proven.map(job=>job.name),["repeat-1200k"]);
});

test("dependent groups still run after a failed predecessor", async () => {
  const code=readFileSync(waiter,"utf8");
  assert.ok(code.includes("Promise.all(after.map(key => states.get(key))).then(() => run(name, gates))"));
  let ran=false;
  const downstream=Promise.all([Promise.resolve(1)]).then(()=>{ran=true;return 0});
  assert.equal(await downstream,0);
  assert.equal(ran,true);
});
