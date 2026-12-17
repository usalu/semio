/** 🧰️ Runs the guarded Paste and history stage with the verified local traversal repair while the command owns the overlay. */
import assert from "node:assert/strict";
import { open } from "node:fs/promises";
import { resolve } from "node:path";
import { restoreDrawTraversal } from "./watch-draw-source-permissions.ts";

const [output, mode] = Bun.argv.slice(2);
assert(mode === undefined || mode === "test");
assert(output && resolve(output).startsWith(resolve(import.meta.dir, "🗑️generated") + "/"));
const log = await open(output, "wx");
const repair = process.platform === "darwin" ? restoreDrawTraversal : async () => {};
await repair();
const args = mode === "test" ? ["test", ".cache/dpr", "--language=en", "--", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎫️shell-holds/🟦️.ts"] : ["typecheck", ".cache/dpr", "--language=en"];
const run = Bun.spawn(["repo", "stage", ...args], { stdout: log.fd, stderr: log.fd });
const interrupt = () => run.kill("SIGINT");
process.once("SIGTERM", interrupt);
process.once("SIGINT", interrupt);
let restoring = false;
let refused = false;
const timer = setInterval(() => {
  if (restoring || refused) return;
  restoring = true;
  void repair().catch(error => {
    refused = true;
    console.error(String(error));
    interrupt();
  }).finally(() => { restoring = false; });
}, 75);
try {
  process.exitCode = await run.exited;
} finally {
  clearInterval(timer);
  process.off("SIGTERM", interrupt);
  process.off("SIGINT", interrupt);
  await log.close();
}
