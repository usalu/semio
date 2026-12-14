import { readFileSync } from "node:fs";
import { cpuUsage } from "node:process";
import { createHash } from "node:crypto";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const owner = resolve("🧰️framework/🔨️modules/🖱️ui/🧬️contract/🆚️line-diff");
const implementation = resolve(owner, "🟦️.ts");
const { lineDiffWork } = await import(pathToFileURL(implementation).href);
const fixture = JSON.parse(readFileSync(resolve(owner, "🧪️tests/🧫️fixtures/🔣️cases.json"), "utf8"));
const samples = 21;
const warmups = 4;
const overlap = fixture.generated.overlap;
const overlapSize = overlap.sizes[0];
const pattern = (size, spec) => Array.from({ length: size }, (_, i) => "v" + ((i + spec.offset) * spec.step) % overlap.modulus);
const prefix = Array.from({ length: 1600 }, (_, i) => "common " + i % 3);
const namedInputs = [
  ["overlapping", pattern(overlapSize, overlap.before), pattern(overlapSize + overlap.afterExtraRows, overlap.after)],
  ["common-prefix", [...prefix, "old"], [...prefix, "new"]],
  ["disjoint", Array.from({ length: 400 }, (_, i) => "before-" + i), Array.from({ length: 400 }, (_, i) => "after-" + i)],
];

function measure(before, after) {
  const started = performance.now();
  const work = lineDiffWork(before, after);
  let progressTurns = 0;
  let longestTurnMs = 0;
  for (;;) {
    const turnStarted = performance.now();
    const step = work.next();
    longestTurnMs = Math.max(longestTurnMs, performance.now() - turnStarted);
    if (step.done) {
      if (step.value.kind !== "complete") throw Error("Line-diff workload did not complete");
      return { durationMs: performance.now() - started, longestTurnMs, progressTurns, rows: step.value.lines.length };
    }
    progressTurns++;
  }
}

function percentile(values, percentile) {
  const sorted = values.slice().sort((a, b) => a - b);
  return sorted[Math.ceil(sorted.length * percentile) - 1];
}

const hostStart = cpuUsage();
const results = namedInputs.map(([name, before, after]) => {
  const left = before.join("\n");
  const right = after.join("\n");
  for (let i = 0; i < warmups; i++) measure(left, right);
  const runs = Array.from({ length: samples }, () => measure(left, right));
  const durations = runs.map((r) => r.durationMs);
  const turns = runs.map((r) => r.longestTurnMs);
  return { name, beforeLines: before.length, afterLines: after.length, p50Ms: percentile(durations, 0.5), p95Ms: percentile(durations, 0.95), longestTurnP95Ms: percentile(turns, 0.95), progressTurns: runs[0].progressTurns, rows: runs[0].rows };
});
console.log(JSON.stringify({ bun: Bun.version, samples, warmups, implementationSha256: createHash("sha256").update(readFileSync(implementation)).digest("hex"), cpuMicroseconds: cpuUsage(hostStart), results }, null, 2));
