/** 🎛️ Publishes the exact Layout cut with its navigation command owner corrected. */
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
const workspace = process.cwd();
const sourceRoot = "/Users/ueli/.l/3f08/c/fdfe09c3d889";
const sourceDigest = "fdfe09c3d889ae667104b9d6cb12d6ee8242036a56172956df3fc519569b5440";
const path = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧱️create-layout-app/🦀️.rs";
const before = "98bbd448226afefd9823a5c81295db9c2b1ec6f59596ae01d46c1c076d0d90ee";
const after = "5499baee8ebbd9f17ccbbf08bd7349e8799d74f02194a5aa12240bbd3b3b1770";
const replace = '"nextPage".into(), "previousPage".into(), ';
const sha = bytes => createHash("sha256").update(bytes).digest("hex");
const original = await readFile(resolve(sourceRoot, path), "utf8");
assert.equal(original.split(replace).length, 3);
assert.equal(sha(original), before);
const fixed = Buffer.from(original.replaceAll(replace, ""));
assert.equal(sha(fixed), after);

const api = await import(resolve("🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts"));
const controller = new AbortController();
const abort = () => controller.abort();
process.once("SIGTERM", abort);
process.once("SIGINT", abort);
try {
  await api.withProjectedCheckoutSnapshotV1({ workspace, sourceDigest, signal: controller.signal,
    amendments: [{ path, before, after }], amendmentBytes: new Map([[path, fixed]]) }, snapshot => {
    console.log("Pinned Layout guest source " + snapshot.digest + " " + snapshot.root);
    const stage = fileURLToPath(new URL("./stage-layout-catalog.ts", import.meta.url));
    return new Promise((ok, fail) => {
      const child = spawn("repo", ["tools", "exec", "--light", "--language=en", "bun", "--",
        stage, "publish-layout-release-component"], {
        cwd: workspace, stdio: "inherit", signal: controller.signal,
        env: { ...process.env, SEMIO_LAYOUT_RELEASE_SNAPSHOT: snapshot.root, SEMIO_OFFLOAD: "never", CARGO_BUILD_JOBS: "1", SEMIO_COMPILER_PARALLELISM: "1" },
      });
      child.once("error", fail);
      child.once("close", (code, signal) => code === 0 ? ok() : fail(Error("Native Layout replay ended with " + (signal ?? code))));
    });
  });
} finally {
  process.off("SIGTERM", abort);
  process.off("SIGINT", abort);
}
