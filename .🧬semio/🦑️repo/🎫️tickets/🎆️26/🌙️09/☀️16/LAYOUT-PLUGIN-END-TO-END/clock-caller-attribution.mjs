import assert from "node:assert/strict";
import { readFileSync, statSync } from "node:fs";

const [profilePath, coveragePath, resultPath] = process.argv.slice(2);
assert.ok(profilePath && coveragePath && resultPath, "usage: bun clock-caller-attribution.mjs WORKER.cpuprofile WORKER.coverage.json svg.json");
for (const path of [profilePath, coveragePath, resultPath]) assert.ok(statSync(path).size <= 64 * 1024 * 1024, `input exceeds 64 MiB: ${path}`);
const profile = JSON.parse(readFileSync(profilePath, "utf8"));
const coverage = JSON.parse(readFileSync(coveragePath, "utf8"));
const result = JSON.parse(readFileSync(resultPath, "utf8"));
assert.ok(profile.nodes.length <= 500000 && profile.samples.length <= 5000000, "profile exceeds bounded analysis");
const nodes = new Map(profile.nodes.map(node => [node.id, node]));
const parents = new Map();
for (const node of profile.nodes) for (const child of node.children ?? []) parents.set(child, node.id);
const hits = new Map();
for (const sample of profile.samples) hits.set(sample, (hits.get(sample) ?? 0) + 1);
const stacks = new Map();
for (const [sample, count] of hits) {
  let id = sample, found = false;
  const callers = [];
  for (let depth = 0; id !== undefined && depth < 64; depth++) {
    const frame = nodes.get(id)?.callFrame;
    if (!frame) break;
    if (frame.functionName === "_trampoline28") found = true;
    else if (found && frame.functionName.startsWith("wasm-function[")) callers.push(`${frame.functionName}@${frame.columnNumber}`);
    id = parents.get(id);
  }
  if (found) { const key = callers.slice(0, 8).join(" <- "); stacks.set(key, (stacks.get(key) ?? 0) + count); }
}
const clocks = coverage.filter(row => row.name === "_trampoline28").reduce((sum, row) => sum + row.calls, 0);
const requests = result.profile?.requests?.turn;
console.log(JSON.stringify({ sha256: result.sha256, elapsedMs: result.ms, clockCalls: clocks, turnWork: requests?.work ?? null, clockCallsPerTurnWork: requests?.work ? clocks / requests.work : null, sampledClockStacks: [...stacks].sort((a, b) => b[1] - a[1]).slice(0, 20).map(([stack, samples]) => ({ stack, samples })) }, null, 2));
