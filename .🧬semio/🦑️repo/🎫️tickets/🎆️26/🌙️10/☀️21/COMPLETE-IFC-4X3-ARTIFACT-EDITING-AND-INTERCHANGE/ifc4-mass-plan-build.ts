/** 📋 Record portable exact IFC4 mass inputs and outputs. */
import { createHash } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { relative, sep } from "node:path";
import { massUpdates } from "./ifc4-mass-overlay.ts";
const hash = (s: string) => createHash("sha256").update(s).digest("hex");
const plan = [...massUpdates()].map(([path, value]) => ({ path: relative(process.cwd(), path).split(sep).join("/"), before: hash(readFileSync(path, "utf8")), after: hash(value), bytes: Buffer.byteLength(value) })).sort((a, b) => a.path.localeCompare(b.path));
writeFileSync(new URL("./ifc4-mass-plan.json", import.meta.url), JSON.stringify(plan, null, 2) + "\n");
console.log(JSON.stringify({ files: plan.length }));
