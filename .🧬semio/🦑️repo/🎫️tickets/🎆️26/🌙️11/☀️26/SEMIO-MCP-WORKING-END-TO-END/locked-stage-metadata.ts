/** 🔒️ Holds the repository's actual stage writer lock around the isolated metadata probe. */
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [overlay, cargo, cargoHome] = process.argv.slice(2);
if (!overlay || !cargo || !cargoHome) throw Error("overlay, pinned Cargo and Cargo home required");
const owner = await import(pathToFileURL(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🟦️.ts")).href);
const release = owner.stageOverlayLockV1(resolve(overlay));
try {
  const task = Bun.spawn(["python3", "-B", resolve(import.meta.dir, "probe-stage-metadata.py"), overlay, cargo, cargoHome, "--pinned-compiler-info", "--allow-stage-lock-update"], { stdout: "inherit", stderr: "inherit", env: process.env });
  process.exitCode = await task.exited;
} finally {
  release();
}
