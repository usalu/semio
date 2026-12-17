import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { join } from "node:path";

const root = process.cwd();
const watch = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🔭️watch");
const { ensureWatcherV1 } = await import(join(watch, "🏗️provision/🟨️.mjs"));
const endOfProbe = new Error("locked Cargo accepted the original watcher package");
try {
  await ensureWatcherV1({
    sourcePath: join(watch, "🦀️rust/🦀️.rs"),
    pinPath: join(watch, "🦀️rust/🔣️.json"),
    outputRoot: join(process.argv[2]!, "watcher-probe-output"),
    workRoot: process.argv[2],
    locate: async () => undefined,
    writable: async () => true,
    compile: async ({ directory }: { directory: string }) => {
      const path = join(directory, "Cargo.lock");
      const before = readFileSync(path, "utf8");
      const result = spawnSync(
        "repo",
        ["tools", "exec", "--cwd=" + directory, "--light", "cargo", "--", "update", "--workspace", "--locked", "--offline"],
        { cwd: root, env: process.env, encoding: "utf8" },
      );
      if (result.status !== 0) throw new Error(result.stderr || String(result.error));
      if (readFileSync(path, "utf8") !== before) throw new Error("locked Cargo changed the watcher lock");
      throw endOfProbe;
    },
  });
} catch (error) {
  if (error !== endOfProbe) throw error;
  console.log(endOfProbe.message);
}
