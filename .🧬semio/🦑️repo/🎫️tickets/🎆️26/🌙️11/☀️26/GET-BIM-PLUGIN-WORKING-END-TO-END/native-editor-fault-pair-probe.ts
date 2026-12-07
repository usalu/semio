import { readFileSync, statSync } from "node:fs";
import { createHash } from "node:crypto";
import { judgeNativeServeExistingPairV1, isNativeServeExistingContractPathV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🚀️serve-existing/🟦️.ts";
const [directory, renderer] = process.argv.slice(2);
const rows = JSON.parse(readFileSync(directory + "/🧾️sources.json", "utf8")).rows.filter(([path]: [string]) => isNativeServeExistingContractPathV1(path)).map(([path, recorded]: [string, string | null]) => {
  let live: string | null = null, liveModifiedAtMs: number | null = null;
  try { live = createHash("sha256").update(readFileSync(path)).digest("hex"); liveModifiedAtMs = statSync(path).mtimeMs; } catch {}
  return { path, recorded, live, liveModifiedAtMs };
});
console.log(rows.length, "contract rows");
console.log(JSON.stringify(judgeNativeServeExistingPairV1(rows, statSync(renderer).mtimeMs)));
