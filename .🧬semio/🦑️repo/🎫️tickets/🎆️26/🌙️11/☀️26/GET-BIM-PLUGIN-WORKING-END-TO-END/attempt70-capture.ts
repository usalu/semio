/** 🧊️ Captures a managed checkout snapshot whose changed files hold what attempt 70 compiled (see attempt70-plan.py).
 * usage: repo tools exec --light bun -- <this file> */
import {spawnSync} from "node:child_process";
import {chmodSync, existsSync, readFileSync, rmSync, statSync, writeFileSync} from "node:fs";
import {join, resolve} from "node:path";
import {captureCheckoutSnapshotV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

const here = import.meta.dirname, repo = resolve(here, "../../../../../../.."), store = "/Volumes/semio-store/v1/blobs";
const blob = (sha: string): string => [join(store, sha.slice(0, 2), sha), join(store, sha)].find(existsSync) ?? (() => {throw Error("missing blob " + sha);})();

const snapshot = await captureCheckoutSnapshotV1({
  workspace: repo,
  signal: new AbortController().signal,
  onEvent: text => console.log("[snapshot] " + text),
  settle: async ({stage, files}) => {
    const out = join(stage, "..", ".attempt70-plan.json");
    const run = spawnSync("python3", ["-I", join(here, "attempt70-plan.py"), out, stage], {stdio: "inherit"});
    if (run.status !== 0) throw Error("plan failed");
    const plan = JSON.parse(readFileSync(out, "utf8")) as {restore: Record<string, string>; unresolved: string[]};
    rmSync(out);
    const table = new Set(files), written: string[] = [], outside: string[] = [];
    for (const [path, sha] of Object.entries(plan.restore)) {
      if (!table.has(path)) {outside.push(path); continue;}
      const target = join(stage, path), mode = statSync(target).mode;
      rmSync(target, {force: true});
      writeFileSync(target, readFileSync(blob(sha)));
      chmodSync(target, mode & 0o777);
      written.push(path);
    }
    console.log(`[attempt70] restored ${written.length}, outside the capture ${outside.length}, unresolved ${plan.unresolved.length}`);
    for (const path of [...outside, ...plan.unresolved]) console.log("[attempt70] NOT restored: " + path);
    return written;
  },
});
console.log("[attempt70] root " + snapshot.root);
