const fs = require("node:fs");
const path = require("node:path");
const { z } = require("zod");
const schema = z.array(z.object({name: z.string(), reverse: z.string(), journey: z.string(), clean: z.boolean(), claimed: z.boolean(), launched: z.boolean(), expected: z.enum(["wait", "launch", "abort"])}));
const cases = schema.parse(JSON.parse(fs.readFileSync(path.join(__dirname, "reverse-continuity-cases.json"), "utf8")));
for (const c of cases) {
  let action = "abort";
  if (c.clean && c.claimed && c.reverse === "live" && c.journey === "live" && !c.launched) action = "wait";
  if (c.clean && c.claimed && c.reverse === "live" && c.journey === "stopped" && !c.launched) action = "wait";
  if (c.clean && c.claimed && c.reverse === "timeout" && c.journey === "live" && !c.launched) action = "wait";
  if (c.clean && c.claimed && c.reverse === "timeout" && c.journey === "stopped") action = c.launched ? "wait" : "launch";
  if (action !== c.expected) throw new Error(c.name);
}
console.log(`${cases.length} independent continuity decisions passed`);
const barrierSchema = z.array(z.object({name: z.string(), ready: z.string(), pid: z.number(), coordinator: z.number(), child: z.boolean(), launcher: z.boolean(), custody: z.boolean(), relay: z.boolean(), target_clear: z.boolean(), expected: z.boolean()}));
const barriers = barrierSchema.parse(JSON.parse(fs.readFileSync(path.join(__dirname, "reverse-barrier-cases.json"), "utf8")));
for (const c of barriers) {
  const ready = c.ready === `${c.pid} ${c.coordinator}\n` && c.child && c.launcher && c.custody && c.relay && c.target_clear;
  if (ready !== c.expected) throw new Error(c.name);
}
console.log(`${barriers.length} independent barrier cases passed`);
const launchSchema = z.array(z.object({name: z.string(), lines: z.array(z.string()), markers: z.record(z.string(), z.number()), expected: z.boolean()}));
const launches = launchSchema.parse(JSON.parse(fs.readFileSync(path.join(__dirname, "reverse-launch-cases.json"), "utf8")));
for (const c of launches) {
  const records = c.lines.flatMap(line => { try { const v = JSON.parse(line); return v && !Array.isArray(v) && typeof v === "object" && Object.keys(v).sort().join(",") === "browser,dev,http" ? [v] : []; } catch { return []; } });
  const valid = records.length === 1 && ["dev", "http", "browser"].every(k => Number.isInteger(records[0][k]) && records[0][k] > 0 && records[0][k] === c.markers[k]);
  if (valid !== c.expected) throw new Error(c.name);
}
console.log(`${launches.length} independent launch-evidence cases passed`);
