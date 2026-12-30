#!/usr/bin/env repo
import { join } from "node:path";
import { runOwnedCommand } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import { receiveOrOpenScriptProcessInvocationV1, scriptInvocationBudget } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { withRootCommandCapacityV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts";

const [, , mode, ...inputs] = process.argv;
const native2d = mode === "--native-2d";
const native3d = mode === "--native-3d";
const native = native2d || native3d;
const gpuProbe = mode === "--gpu-probe";
const flowGzipProbe = mode === "--flow-gzip-probe";
const rootWorker = mode === "--root-worker";
const directUnavailable = mode === "--direct-unavailable";
const label = native ? `root:procedural native ${native2d ? "2D" : "3D"} browser` : "root:procedural preview browser";
const probe = join(import.meta.dirname, native2d ? "poc-smoke.mjs" : native3d ? "poc-3d-smoke.mjs" : flowGzipProbe ? "flow-engine-gzip-browser.mjs" : gpuProbe ? "gpu-prerequisite-probe.mjs" : rootWorker ? "preview-root-worker.mjs" : directUnavailable ? "preview-direct-unavailable.mjs" : "interactive-preview-browser.mjs");
await receiveOrOpenScriptProcessInvocationV1(process.env, "procedural:preview-browser-proof", (invocation) =>
  withRootCommandCapacityV1(label, async (environment) => {
    await runOwnedCommand(
      process.execPath,
      [probe, ...(native || flowGzipProbe || gpuProbe || rootWorker || directUnavailable ? inputs : process.argv.slice(2))],
      process.cwd(),
      label,
      scriptInvocationBudget(invocation, 0),
      { env: { ...process.env, ...environment }, signal: invocation.control.signal },
    );
  }, { megabytes: native ? 2048 : 1024, signal: invocation.control.signal }),
);
