/** 🧰️ Uses the existing resolved-Node fleet action to check browser placement. */
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { spawnSync } from "node:child_process";
import { join } from "node:path";
import { offloadCommandV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🟦️.ts";

const worker = process.argv[2];
if (!/^g1-(?:server|m[0-9]{2})$/u.test(worker ?? "")) throw new Error("Use a declared worker origin");
const lookup = spawnSync("repo", ["tools", "exec", "--light", "--language=en", "node", "--", "-p", "process.execPath"], { encoding: "utf8" });
const node = lookup.stdout.trim().split(/\r?\n/u).find(row => row.startsWith("/") || /^[A-Z]:[\\/]/iu.test(row));
if (lookup.status !== 0 || !node) throw new Error("The registered Node runtime is unavailable");
const sha = createHash("sha256");
for await (const chunk of createReadStream(node)) sha.update(chunk);
const root = join(import.meta.dir, "🗑️generated", "fl");
const environment = { ...process.env, SEMIO_WORKSPACE_ROOT: process.cwd(), SEMIO_OFFLOAD: "pin:" + worker };
const controller = new AbortController();
const abort = () => controller.abort();
process.once("SIGTERM", abort);
process.once("SIGINT", abort);
try {
  const outcome = await offloadCommandV1({
    root, environment, tool: { name: "node", digest: sha.digest("hex") },
    label: "layout-pages-browser-capability", key: null, seconds: 15, predictedMilliseconds: 3000,
    peakMegabytes: 512, signal: controller.signal,
    arguments: ["@root/browser-capability.mjs", "@root/out/browser-capability.json"],
    inputs: new Map([["browser-capability.mjs", join(import.meta.dir, "fleet-browser-capability.mjs")]]),
    outputs: new Map([["out/browser-capability.json", join(root, worker + ".json")]]), onStage: stage => console.log(stage),
  });
  const result = outcome.kind === "done" ? { kind: outcome.kind, origin: outcome.origin, stdout: outcome.stdout } : outcome;
  console.log(JSON.stringify(result));
  if (outcome.kind !== "done") process.exitCode = 1;
} finally {
  process.off("SIGTERM", abort);
  process.off("SIGINT", abort);
}
