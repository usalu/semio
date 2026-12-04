import { writeFileSync } from "node:fs";
import { join, resolve, isAbsolute } from "node:path";
import { receiveScriptProcessInvocation } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { currentWgpuRendererWasmV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🟦️.ts";
import { repositoryCachePartitionRootDataV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts";
import { frameworkOsViteArtifactPathsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🟦️.ts";

import { rendererHashes } from "./🔍️canonical-wgpu-identity.mjs";
import { runId } from "./🔍️watch-evidence.mjs";

const workspace = process.env.SEMIO_WORKSPACE_ROOT;
if (!workspace || !isAbsolute(workspace)) throw Error("Absolute workspace required");
const output = frameworkOsViteArtifactPathsV1(repositoryCachePartitionRootDataV1(workspace, "products"), "prototype").renderer.directory;
await receiveScriptProcessInvocation(process.env, async invocation => {
  const id = process.env.SEMIO_PROBE_RUN_ID;
  const started = Date.now();
  const before = id ? await rendererHashes(output) : undefined;
  const current = await currentWgpuRendererWasmV1(workspace, invocation, "prototype", output);
  if (id) {
    runId(id);
    const files = await rendererHashes(output);
    if (!current || JSON.stringify(files) !== JSON.stringify(before)) throw Error("Renderer publication changed or is not current");
    const receipt = { kind: "wgpu-renderer-current-source-witness", current, id, started, finished: Date.now(), files };
    const path = join(import.meta.dir, "🗑️generated", `wgpu-renderer-witness-${id}.json`);
    writeFileSync(path, JSON.stringify(receipt), { flag: "wx" });
    console.log(JSON.stringify({ ...receipt, path: resolve(path) }));
  } else console.log(JSON.stringify({ kind: "wgpu-renderer-current-source-witness", current }));
});
