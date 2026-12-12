import { readFileSync } from "node:fs";
const f = process.argv[2], rows = readFileSync(f, "utf8").split("\n").filter(Boolean).map(l => JSON.parse(l));
for (const r of rows) console.log(r.status.padEnd(5), r.id.padEnd(34), String(r.effectMs ?? "-").padStart(6), "/", String(r.interactiveMs ?? "-").padEnd(5), r.effectStep ?? "", r.steps ? JSON.stringify(r.steps.map(s => `${s.step}:${s.ms}`)) : "");
