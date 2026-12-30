/** 📋️ Reports exact run and compiler artifact evidence for the sealed Layout proof. */
import * as fs from "node:fs";
import path from "node:path";
import { createInterface } from "node:readline";
const [native, verify, install] = process.argv.length === 5 ? process.argv.slice(2) : [
  "20261228T111450692Z-41974-b43xr3",
  "20261228T115344082Z-22819-aatvy5",
  "20261228T115348909Z-23019-pdop7a",
];
const base = "/Users/ueli/.l/3f08/x/p-16c1dec9/m/components/runs";
const lines = async function* (file) {
  if (!fs.existsSync(file)) return;
  const input = fs.createReadStream(file, { highWaterMark: 65536 });
  try {
    for await (const line of createInterface({ input, crlfDelay: Infinity })) yield line;
  } catch (error) {
    if (error.code !== "ENOENT") throw error;
  }
};
const keep = (rows, line, limit) => {
  rows.push(line);
  if (rows.length > limit) rows.shift();
};
const reports = [];
const compilerAttempts = new Set();
let nativeStart;
for (const id of [native, verify, install]) {
  const root = path.join(".cache/f/runs", id);
  const state = JSON.parse(fs.readFileSync(path.join(root, "run.json"), "utf8"));
  if (id === native) nativeStart = Date.parse(native.slice(0, 4) + "-" + native.slice(4, 6) + "-" + native.slice(6, 8) + "T" + native.slice(9, 11) + ":" + native.slice(11, 13) + ":" + native.slice(13, 15) + "." + native.slice(15, 18) + "Z");
  const report = { id, state: state.state, code: state.exitCode, output: [] };
  for await (const line of lines(path.join(root, "output.log"))) {
    if (line && line.length < 770) keep(report.output, line, 5);
    const generation = line.match(/warm generation [^\n]*\/runs\/([a-z0-9]+):/iu)?.[1];
    if (generation) report.nativeGeneration = generation;
    const attempt = line.match(/unit-cache attempt ([a-f0-9]{64})/u)?.[1];
    if (id === native && attempt) compilerAttempts.add(attempt);
    if (line.includes("failed on broker admission") || line.includes("fertige Einheiten bleiben erhalten")) report.retry = line;
  }
  reports.push(report);
}
console.log(JSON.stringify({reports}));
const generation = reports[0].nativeGeneration;
if (generation) {
  const dir = path.join(base,generation,"l");
  const stream = path.join(dir,"cargo-release-00-lean.jsonl");
  let artifacts = 0;
  const targets = new Set(), recent = [], important = [];
  for await (const line of lines(stream)) {
    if (!line.includes('"reason":"compiler-artifact"')) continue;
    try {
      const row = JSON.parse(line);
      if (row.reason !== "compiler-artifact") continue;
      const name = row.target.name;
      artifacts++;
      if (/layout_layout_(?:diff|mutations)|hub_layout_component/u.test(name)) targets.add(name);
      keep(recent,name,6);
    } catch (error) {
      if (!(error instanceof SyntaxError)) throw error;
    }
  }
  for await (const line of lines(path.join(dir,"cargo-release-00-lean.log"))) {
    if (line.length < 770 && /^[ ]*Compiling .*layout-layout-(?:diff|mutations)|^\[unit-cache\].*layout_layout_(?:diff|mutations)|WardenCancelled|admission-tempfail/u.test(line)) keep(important,line,8);
  }
  console.log(JSON.stringify({generation, artifactStream: fs.existsSync(stream), artifacts, targets:[...targets], recent, important}));
}
if (compilerAttempts.size > 0) {
  const journal = path.resolve(base, "../../u/x");
  const exactKeys = new Set();
  const compiler = [], fleet = [];
  for await (const line of lines(path.join(journal, "g.jsonl"))) {
    if (!line.includes("semio_hub_layout_component")) continue;
    try {
      const {crate, attempt, key, atMs, kind, reason, waitedMs} = JSON.parse(line);
      if (crate !== "semio_hub_layout_component" || !compilerAttempts.has(attempt)) continue;
      if (key) exactKeys.add(key);
      keep(compiler, {at: new Date(atMs).toISOString(), kind, reason: reason?.slice(0, 180), waitedMs}, 6);
    } catch (error) {
      if (!(error instanceof SyntaxError)) throw error;
    }
  }
  for await (const line of lines(path.join(journal, "offload.jsonl"))) {
    if (!line.includes("semio_hub_layout_component")) continue;
    try {
      const {crate, key, atMs, kind, reason, detail, milliseconds} = JSON.parse(line);
      if (crate !== "semio_hub_layout_component" || atMs < nativeStart || !exactKeys.has(key)) continue;
      keep(fleet, {at: new Date(atMs).toISOString(), kind, reason, detail: detail?.slice(0, 180), milliseconds}, 6);
    } catch (error) {
      if (!(error instanceof SyntaxError)) throw error;
    }
  }
  console.log(JSON.stringify({finalCompiler:compiler, finalFleet:fleet}));
}
