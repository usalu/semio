#!/usr/bin/env repo
import { join } from "node:path";
import { runOwnedCommand } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import { receiveOrOpenScriptProcessInvocationV1, scriptInvocationBudget } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { withRootCommandCapacityV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts";

const [, , mode, ...inputs] = process.argv;
const native2d = mode === "--native-2d";
const gpuProbe = mode === "--gpu-probe";
const flowGzipProbe = mode === "--flow-gzip-probe";
const rootWorker = mode === "--root-worker";
const directUnavailable = mode === "--direct-unavailable";
const label = native2d ? "root:procedural native 2D browser" : "root:procedural preview browser";
const probe = join(import.meta.dirname, mode === "--cancel" ? "preview-offline-cancel.mjs" : mode === "--lifecycle" ? "preview-offline-lifecycle.mjs" : mode === "--candidate" ? "preview-offline-candidate.mjs" : "preview-offline-reload.mjs");
await receiveOrOpenScriptProcessInvocationV1(process.env, "procedural:preview-browser-proof", (invocation) =>
  withRootCommandCapacityV1(label, async (environment) => {
    await runOwnedCommand(
      process.execPath,
      [probe, ...process.argv.slice(2)],
      process.cwd(),
      label,
      scriptInvocationBudget(invocation, 0),
      { env: { ...process.env, ...environment }, signal: invocation.control.signal },
    );
  }, { megabytes: native2d ? 2048 : 1024, signal: invocation.control.signal }),
);
