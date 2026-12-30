/** 🔀️ Names the sources recorded in every warm lane of the shared store for the root that compiles next, with the rebase the component build runs before Cargo: `rebase-lanes.ts <root> [--dry]`. Cargo re-hashes a source outside its package at the recorded absolute path, so without this a unit is called fresh from another tree.
 * @see ./check-from-capture.py */
import { existsSync, readdirSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { rebaseDepInfoV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🔀️snapshot-rebase/🟦️.ts";

const live = process.cwd(), root = resolve(process.argv[2]!), dry = process.argv.includes("--dry");
const captures = /\/[^\u0000]*?\/\.l\/[0-9a-f]+\/c\/[0-9a-f]{12}(?=\/)/gu;
let scanned = 0, renamed = 0, dropped = 0;
function* depInfos(directory: string): Generator<string> {
  for (const entry of readdirSync(directory, { withFileTypes: true })) {
    const path = join(directory, entry.name);
    if (entry.isDirectory()) yield* depInfos(path);
    else if (entry.isFile() && entry.name.startsWith("dep-")) yield path;
  }
}
const lanes = join(live, ".cache/b/r/m/u/l");
for (const path of existsSync(lanes) ? depInfos(lanes) : []) {
  scanned += 1;
  let bytes = readFileSync(path), changed = false, lost = false;
  const others = new Set([live, ...(bytes.toString("utf8").match(captures) ?? []).map((match) => match.slice(match.indexOf("/")))]);
  others.delete(root);
  for (const from of others) {
    const next = rebaseDepInfoV1(bytes, root, from);
    if (next === undefined) { lost = bytes.includes(from + "/"); if (lost) break; continue; }
    if (!next.equals(bytes)) { bytes = next; changed = true; }
  }
  if (lost) { dropped += 1; if (!dry) rmSync(path); }
  else if (changed) { renamed += 1; if (!dry) { writeFileSync(path + ".rebase", bytes); renameSync(path + ".rebase", path); } }
}
process.stdout.write(`[rebase-lanes]${dry ? " dry" : ""} ${scanned} dep-info files, ${renamed} renamed to ${root}, ${dropped} dropped\n`);
