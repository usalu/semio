import { readFileSync, readdirSync, statSync } from "node:fs";
import { join } from "node:path";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
const root = join(import.meta.dir, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog");
const files: string[] = [];
const walk = (dir: string): void => { for (const n of readdirSync(dir)) { const p = join(dir, n); if (statSync(p).isDirectory()) walk(p); else if (n === "🔣️.json") files.push(p); } };
walk(root);
const [id, pose] = process.argv[2]!.split("/");
const asset = JSON.parse(readFileSync(files.find((f) => f.includes(`/${id}/`))!, "utf8")).asset;
const st = evaluate(asset, { kind: "pose", pose } as never, { kind: "scale", scale: { denominator: 100 } } as never);
for (const l of st.loads) console.log("load", l.id, l.bone, JSON.stringify(l.at), l.z, l.fxN, l.fyN, l.fzN);
for (const [b, v] of Object.entries(st.bones)) { const f = (v as any).frame; if (Math.abs(f.o.z) > 1e-6 || Math.abs(f.u.z) > 1e-6 || Math.abs(f.v.z)>1e-6) console.log("bone off-plane", b, JSON.stringify(f.o), JSON.stringify(f.u), JSON.stringify(f.v)); }
