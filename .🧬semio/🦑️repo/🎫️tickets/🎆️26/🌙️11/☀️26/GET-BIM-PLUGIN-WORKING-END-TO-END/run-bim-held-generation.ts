import assert from "node:assert/strict";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const root = process.cwd();
const api = resolve(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🟦️.ts");
const { snapshotRunV1 } = await import(pathToFileURL(api).href);
const args = process.argv.slice(2);
const target = process.env.BIM_HELD_TARGET ?? "react";
assert.ok(target === "react" || target === "native", "Expected a React or native playground target");
const environment: NodeJS.ProcessEnv = { ...process.env, SEMIO_SOURCE_SNAPSHOT_MODE: "on", SEMIO_SOURCE_SNAPSHOT_FRESH: "1" };
delete environment.SEMIO_DEV_STALE_COMPONENT_POLICY;
const run = await snapshotRunV1({
  root,
  cwd: root,
  operation: ["dev"],
  mode: "root",
  lane: process.env.BIM_HELD_LANE ?? "bim-browser",
  entry: resolve(root, "📜️script.ts"),
  arguments: args.length === 1 && args[0] === "--probe" ? ["dev", "--help"] : ["dev", "playground", "bim", target, "prototype", ...args],
  environment,
});
assert.equal(run.kind, "spawned", "A held root snapshot is required");
assert.equal(run.receipt.consistent, true, "The held source generation was inconsistent");
console.log(JSON.stringify({ root: run.receipt.snapshotRoot, digest: run.receipt.digest, files: run.receipt.files, code: run.code }));
process.exitCode = run.code;
