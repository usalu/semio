import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
const root = "/Users/ueli/Documents/semio";
const source = readFileSync(join(root, "🧰️framework/🛍️products/💻️os/🧪️testing/⚖️scale/📽️projection/🟦️.ts"), "utf8")
  .replace(/^import \{ findWorkspaceRoot \}.*$/m, "").replace(/^const repoRoot = findWorkspaceRoot\(\);$/m, "");
const dir = join(import.meta.dirname, "🗑️generated");
mkdirSync(dir, { recursive: true });
const file = join(dir, "scale-fixture-projection.ts");
writeFileSync(file, source);
const { renderScaleFixtureArtifacts, scaleFixtureFlag } = await import(pathToFileURL(file).href);
const vectors = [[2, 3, 1], [3, 2, 7], [0, 0, 1], [1, 1, 4294967295], [2, 2, 0], [1, 5, 123456789], [4, 1, -5], [2, 2, 1.5], [3, 1, 4294967296], [1, 1, NaN]].map(([plugins, extensions, seed]) => {
  const { registryJson, catalogJson, registry } = renderScaleFixtureArtifacts(plugins, extensions, seed);
  return { plugins: Number.isNaN(plugins) ? null : plugins, extensions, seed: Number.isNaN(seed) ? "NaN" : seed, registryJson, catalogJson };
});
const flags = [[["--plugins", "3"], "plugins", 50], [["--plugins=4"], "plugins", 50], [["--seed"], "seed", 1], [["x", "--extensions", "7", "--extensions=9"], "extensions", 50], [["--seed=0x10"], "seed", 1], [["--seed", " "], "seed", 1], [["--seed=abc"], "seed", 1], [[], "seed", 1]].map(([segments, name, fallback]) => ({ segments, name, fallback, value: Object.is(scaleFixtureFlag(segments, name, fallback), NaN) ? "NaN" : scaleFixtureFlag(segments, name, fallback) }));
const out = process.argv[2];
writeFileSync(out, JSON.stringify({ vectors, flags }, null, 1) + "\n");
console.log("vectors", vectors.length);
