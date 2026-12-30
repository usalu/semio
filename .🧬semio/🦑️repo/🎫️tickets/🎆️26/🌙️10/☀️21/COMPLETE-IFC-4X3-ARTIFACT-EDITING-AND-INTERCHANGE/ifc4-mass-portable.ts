/** ⚖️ Verify exact preimages and postimages of the IFC4 mass proposal. */
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { relative, resolve, sep } from "node:path";
import { massUpdates } from "./ifc4-mass-overlay.ts";
import plan from "./ifc4-mass-plan.json";
const hash = (value: string) => createHash("sha256").update(value).digest("hex");
export function massRelease() {
  const updates = massUpdates(), portable = new Map<string, string>();
  if (updates.size !== plan.length) throw Error("mass plan scope");
  for (const entry of plan) {
    const path = resolve(entry.path), value = updates.get(path);
    if (hash(readFileSync(path, "utf8")) !== entry.before || value === undefined || hash(value) !== entry.after || Buffer.byteLength(value) !== entry.bytes) throw Error(`mass plan mismatch: ${entry.path}`);
    if (relative(process.cwd(), path).split(sep).join("/") !== entry.path || portable.has(entry.path)) throw Error("mass plan path");
    portable.set(entry.path, value);
  }
  return portable;
}
