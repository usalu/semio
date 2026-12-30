import { statSync } from "node:fs";
const binary = ".cache/b/r/m/u/l/p0d5a4/debug/build/semio-framework-io-sqlite-model/187b7042ee7c51e7/out/semio_framework_io_sqlite_model-187b7042ee7c51e7";
const root = "🧰️framework/🔨️modules/🚪️io/🪶️sqlite-snapshot/🏛️model";
for (const source of [root + "/🦀️.rs", root + "/🪜️format-steps/🦀️.rs", root + "/🪜️format-steps/🧪️tests/🔣️.json"]) if (statSync(source).mtimeMs > statSync(binary).mtimeMs) throw new Error(`stale binary: ${source}`);
for (const args of [["--list"], ["component::format_steps::tests::", "--nocapture"]]) {
  const result = Bun.spawnSync([binary, ...args], { stdout: "inherit", stderr: "inherit" });
  if (result.exitCode !== 0) process.exit(result.exitCode ?? 1);
}
