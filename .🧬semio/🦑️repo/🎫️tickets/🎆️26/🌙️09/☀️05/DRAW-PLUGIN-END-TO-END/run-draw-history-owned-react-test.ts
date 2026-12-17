/** 🧪️ Runs the React owner config against the exact guarded Draw history stage. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { withStageOverlayV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🟦️.ts";
import { restoreDrawTraversal } from "./watch-draw-source-permissions.ts";

const root = process.cwd();
const directory = resolve(".cache/dh1");
const testFile = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎫️shell-holds/🟦️.ts";
const config = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts";
const controller = new AbortController();
const interrupt = () => controller.abort(new Error("History stage test cancelled"));
process.once("SIGTERM", interrupt);
process.once("SIGINT", interrupt);
const repair = process.platform === "darwin" ? restoreDrawTraversal : async () => {};
await repair();
let restoring = false;
const timer = setInterval(() => {
  if (restoring || controller.signal.aborted) return;
  restoring = true;
  void repair().catch(error => controller.abort(error)).finally(() => { restoring = false; });
}, 75);
try {
  const request = { root, directory, files: [testFile], language: "en" as const, environment: process.env, notice: console.log, signal: controller.signal };
  process.exitCode = await withStageOverlayV1(request, {}, async overlay => {
    const { bases } = JSON.parse(await readFile(resolve(directory, "stage.json"), "utf8")) as { bases: Record<string, string> };
    for (const [file, digest] of Object.entries(bases)) {
      const current = new Bun.CryptoHasher("sha256").update(await readFile(resolve(root, file))).digest("hex");
      assert.equal(current, digest);
      assert((await readFile(resolve(overlay, file))).equals(await readFile(resolve(directory, "tree", file))));
    }
    const test = resolve(overlay, testFile);
    const ownerConfig = resolve(overlay, config);
    const run = Bun.spawn(["repo", "tools", "exec", "--light", "vitest", "--", "run", "--config", ownerConfig, test],
      { cwd: overlay, env: { ...process.env, SEMIO_TEST_LEVEL: "long", SEMIO_OFFLOAD: "never" }, stdout: "inherit", stderr: "inherit" });
    const abort = () => run.kill("SIGINT");
    controller.signal.addEventListener("abort", abort, { once: true });
    const deadline = setTimeout(abort, 120_000);
    try { return await run.exited; }
    finally { clearTimeout(deadline); controller.signal.removeEventListener("abort", abort); }
  });
} finally {
  clearInterval(timer);
  process.off("SIGTERM", interrupt);
  process.off("SIGINT", interrupt);
}
