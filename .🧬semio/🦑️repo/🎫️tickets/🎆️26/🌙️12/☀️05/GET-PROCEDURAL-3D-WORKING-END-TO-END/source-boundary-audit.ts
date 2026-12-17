import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";

const root = process.cwd();
const { readRustSourceClosureV1, rustSourceCountsV1 } = await import(
  join(root, "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts")
);
const [repo, ...directories] = process.argv.slice(2);
if (!repo || !directories.length) {
  throw new Error("Provide the repo executable followed by crate source directories");
}

async function loadCfg(args: string[]) {
  const command = Bun.spawn([repo, "tools", "exec", "rustc", "--", "--print", "cfg", ...args], { stdout: "pipe", stderr: "inherit" });
  const [source, status] = await Promise.all([new Response(command.stdout).text(), command.exited]);
  if (status !== 0) throw new Error(`The repository Rust compiler returned ${status}`);
  return source.split(/\r?\n/).filter(line => /^[a-z_][a-z0-9_]*(?:="[^"]*")?$/.test(line))
    .map(line => line.replaceAll('"', ""));
}

const hostTest = await loadCfg(["--test"]);
const wasm = await loadCfg(["--target", "wasm32-wasip2"]);
if (!hostTest.includes("test") || !wasm.includes("target_arch=wasm32")) {
  throw new Error("Expected Rust host-test and wasm32 compiler cfg output");
}

for (const directory of directories) {
  const sourceDirectory = resolve(root, directory);
  for (const [variant, cfg] of [
    ["host test", hostTest],
    ["host lib", hostTest.filter(value => value !== "test")],
    ["wasm lib", wasm],
  ] as const) {
    const source = await readRustSourceClosureV1(
      [join(sourceDirectory, "🦀️.rs")],
      root,
      cfg,
      async path => {
        try {
          return await readFile(path);
        } catch (error) {
          if ((error as NodeJS.ErrnoException).code === "ENOENT") return null;
          throw error;
        }
      },
      { manifestDirectory: join(sourceDirectory, "📦️packages", "🦀️rust") },
      undefined,
      false,
    );
    const counts = rustSourceCountsV1(source);
    const largest = source.filter(row => row.kind === "source").sort((left, right) => right.bytes - left.bytes)
      .slice(0, 15).map(row => [row.path, row.bytes, row.activeLines]);
    console.log(JSON.stringify({ directory, variant, counts, hardBoundary: counts.files <= 32 && counts.bytes <= 262144, largest }));
  }
}
