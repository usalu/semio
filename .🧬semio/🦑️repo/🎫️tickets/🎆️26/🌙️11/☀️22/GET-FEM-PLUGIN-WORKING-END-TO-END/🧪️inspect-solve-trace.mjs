import { readFileSync } from "node:fs";

const trace = JSON.parse(readFileSync(process.argv[2], "utf8"));
const calls = trace.calls.flatMap(entry => entry.calls ?? []);
const polls = calls.filter(call => call.function === "poll");
const effects = polls.flatMap(call => (call.outcome?.ok?.effects ?? []).map(effect => ({ seq: call.seq, effect })));
const counts = Object.fromEntries([...new Set(effects.map(({ effect }) => effect.tag))].map(tag => [tag, effects.filter(({ effect }) => effect.tag === tag).length]));
const jobs = effects.filter(({ effect }) => effect.tag === "spawn-job" && effect.val.kind === "semio.fem2d.mounted-analysis").map(({ seq, effect }) => {
  const b = Buffer.from(effect.val.input.$bytes, "base64");
  return { seq, job: effect.val.job.$int, shell: b.readUInt16LE(1), app: b.readUInt32LE(3), base: b.readBigUInt64LE(7).toString(), generation: b.readBigUInt64LE(15).toString(), revision: b.subarray(23, 55).toString("hex") };
});
console.log(JSON.stringify({ hash: trace.calls[0]?.wasmSha256, calls: calls.length, polls: polls.length, counts, jobs }, null, 2));
