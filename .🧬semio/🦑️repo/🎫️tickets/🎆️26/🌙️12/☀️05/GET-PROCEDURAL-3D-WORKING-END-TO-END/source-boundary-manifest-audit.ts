import { readFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";

const root = process.cwd();
const { readRustSourceClosureV1, rustSourceCountsV1 } = await import(join(root, "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"));
const [repo, ...manifests] = process.argv.slice(2);
if (!repo || !manifests.length) throw new Error("Provide the repo executable and Cargo manifests");

async function rustCfg(args: string[]) {
  const command = Bun.spawn([repo, "tools", "exec", "rustc", "--", "--print", "cfg", ...args], { stdout: "pipe", stderr: "inherit" });
  const [output, status] = await Promise.all([new Response(command.stdout).text(), command.exited]);
  if (status !== 0) throw new Error(`Rust configuration exited ${status}`);
  return output.split(/\r?\n/).filter(line => /^[a-z_][a-z0-9_]*(?:="[^"]*")?$/.test(line)).map(line => line.replaceAll('"', ""));
}

const host = await rustCfg(["--test"]);
const wasm = await rustCfg(["--target", "wasm32-wasip2"]);
if (!host.includes("test") || !wasm.includes("target_arch=wasm32")) throw new Error("Missing expected compiler configurations");
for (const input of manifests) {
  const manifest = resolve(root, input);
  const parsed = Bun.TOML.parse(await readFile(manifest, "utf8")) as any;
  const directory = dirname(manifest);
  const source = resolve(directory, parsed.lib?.path ?? "src/lib.rs");
  const boundary = parsed.package?.metadata?.semio?.["rust-source-boundary"] ?? {};
  const maxBytes = boundary.maxSourceBytes ?? 262144;
  const maxFiles = boundary.maxSourceFiles ?? 32;
  for (const [variant, cfg] of [["host test", host], ["host lib", host.filter(v => v !== "test")], ["wasm lib", wasm]] as const) {
    const closure = await readRustSourceClosureV1([source], root, cfg, async path => {
      try { return await readFile(path); } catch (error) { if ((error as NodeJS.ErrnoException).code === "ENOENT") return null; throw error; }
    }, { manifestDirectory: directory }, undefined, false);
    const counts = rustSourceCountsV1(closure);
    console.log(JSON.stringify({ package: parsed.package.name, input, variant, counts, maxBytes, maxFiles, pass: counts.bytes <= maxBytes && counts.files <= maxFiles }));
    if (variant === "wasm lib") console.log(JSON.stringify(closure));
  }
}
