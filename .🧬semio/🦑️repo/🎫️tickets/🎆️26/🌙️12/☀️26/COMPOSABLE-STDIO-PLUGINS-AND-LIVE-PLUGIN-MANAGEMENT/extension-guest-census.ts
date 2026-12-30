import { readdirSync, readFileSync, existsSync } from "node:fs";
import { join } from "node:path";
import { verifySemanticDescriptorPairBytesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts";
let count = 0, admitted = 0;
function walk(dir: string): void {
  for (const row of readdirSync(dir, { withFileTypes: true })) {
    const path = join(dir, row.name);
    if (row.isDirectory()) { if (!["node_modules", "target", "🤖️generated"].includes(row.name)) walk(path); continue; }
    if (row.name !== "🔣️.json" || !path.includes("🧩️component")) continue;
    let descriptor: any;
    try { descriptor = JSON.parse(readFileSync(path, "utf8")); } catch { continue; }
    if (descriptor.role !== "extension") continue;
    count++;
    const pair = join(dir, "🛂️.descriptor.semio");
    if (!existsSync(pair)) { console.log("MISSING", path); continue; }
    try { const result = verifySemanticDescriptorPairBytesV1(readFileSync(path), readFileSync(pair)); admitted++; console.log("ADMITTED", result.pluginId, path); }
    catch (error) { console.log("REFUSED", path, error instanceof Error ? error.message : String(error)); }
  }
}
walk("✏️s/🔌️plugins");
console.log("TOTAL", count, "ADMITTED", admitted);
