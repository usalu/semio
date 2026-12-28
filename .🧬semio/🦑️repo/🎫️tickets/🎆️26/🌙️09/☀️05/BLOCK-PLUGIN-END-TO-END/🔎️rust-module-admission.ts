import { existsSync, readFileSync, statSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const root = resolve(process.argv[2] ?? ".");
const input = JSON.parse(readFileSync(process.argv[3]!, "utf8")) as [string, number, string, string][];
const production = [...new Set(input.filter(([importer, , name, target]) =>
  !importer.includes("🧪️tests") && !target.includes("🧪️tests") && name !== "tests").map(([importer]) => importer))].sort();
const ownerPath = "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const { createRustSourceAnalysisV1, readRustSourceClosureV1 } = await import(pathToFileURL(join(root, ownerPath)).href);

const analysis = createRustSourceAnalysisV1(12 * 1024 * 1024);
const cfg = ['target_arch=wasm32', 'target_family=wasm', 'target_os=wasi', 'target_env=p2', 'target_pointer_width=32', 'target_endian=little', 'panic=abort', 'target_has_atomic=8', 'target_has_atomic=16', 'target_has_atomic=32', 'target_has_atomic=64', 'target_has_atomic=ptr'];
const counts = new Map<string, number>();
const missing = new Set<string>();

function manifestDirectory(importer: string): string {
  let directory = dirname(join(root, importer));
  while (directory !== root && !existsSync(join(directory, "Cargo.toml"))) directory = dirname(directory);
  return directory;
}

async function read(path: string): Promise<Uint8Array | null> {
  const local = relative(root, path);
  if (local === ".." || local.startsWith("../")) return null;
  try {
    const stat = statSync(path);
    return stat.isFile() && stat.size <= 16_777_216 ? readFileSync(path) : null;
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code === "ENOENT") return null;
    throw error;
  }
}

for (const importer of production) {
  try {
    await readRustSourceClosureV1([importer], root, cfg, read, {
      manifestDirectory: manifestDirectory(importer),
      generated: () => undefined,
      compilerGenerated: () => undefined,
    }, analysis, false);
    counts.set("resolved", (counts.get("resolved") ?? 0) + 1);
  } catch (error) {
    const diagnostic = error as { key?: string; values?: Record<string, unknown> };
    const key = diagnostic.key ?? "unclassified";
    counts.set(key, (counts.get(key) ?? 0) + 1);
    if (key === "process.source.unresolved-module" || key === "process.source.missing-input") {
      missing.add(JSON.stringify({ importer, ...diagnostic.values }));
    }
  }
}

console.log(JSON.stringify({ roots: production.length, counts: Object.fromEntries(counts), missing: [...missing].map(row => JSON.parse(row)) }));
