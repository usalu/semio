const fs = require("node:fs");
const path = require("node:path");
const { z } = require("zod");
const schema = z.array(z.object({name: z.string(), incumbent: z.string(), old_empty: z.boolean(), shadow_empty: z.boolean(), hub_marker: z.boolean(), chain: z.boolean(), expected: z.enum(["abort", "wait", "run"])}));
const cases = schema.parse(JSON.parse(fs.readFileSync(path.join(__dirname, "observer-successor-cases.json"), "utf8")));
for (const c of cases) {
  const action = ["live", "timeout"].includes(c.incumbent) && c.old_empty && c.shadow_empty && c.hub_marker && c.chain ? (c.incumbent === "timeout" ? "run" : "wait") : "abort";
  if (action !== c.expected) throw new Error(c.name);
}
console.log(`${cases.length} independent decisions passed`);
const targetSchema = z.array(z.object({name: z.string(), marker: z.number().nullable(), pid: z.number(), reverse_live: z.boolean(), restart_parent: z.boolean(), restart_grandparent: z.boolean(), expected: z.enum(["abort", "pending", "target"])}));
const targets = targetSchema.parse(JSON.parse(fs.readFileSync(path.join(__dirname, "observer-target-cases.json"), "utf8")));
for (const c of targets) {
  const action = c.marker === null ? (c.reverse_live && c.restart_parent && c.restart_grandparent ? "pending" : "abort") : (c.marker === c.pid ? "target" : "abort");
  if (action !== c.expected) throw new Error(c.name);
}
console.log(`${targets.length} independent target transitions passed`);
