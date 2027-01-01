/** 🪞️ Compares selected frontend source, asset, and resolution inputs with the program snapshot or a recorded digest set.
 * repo tools exec --light bun -- <this file> <snapshot> [--record=<file>] [--check=<file>], from the workspace root. */
import { createHash } from "node:crypto";
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

const roots = [
  "🧰️framework/🛍️products/💻️os",
  "🧰️framework/🔨️modules",
  "🧰️framework/🔨️modules/🖱️ui/🧱️elements/🧪️NavbarExampleSelect",
  "🧰️framework/📦️packages",
  "✏️s/🧑‍💻dev/🎭️variants/🖨️raster",
  "✏️s/🧑‍💻dev/🚀️entry",
  "✏️s/🧑‍💻dev/🧩️catalog",
  "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧮️calculation/🎛️functions",
];
const explicitInputs = [
  "package.json",
  "bun.lock",
  "tsconfig.json",
  "🧰️framework/🔨️modules/🛂️manifest/🤖️generated/🎚️ui-axes/🟦️.ts",
];
const frontendInput = /\.(?:[cm]?[jt]sx?|json|css|html|svg|ico|png|jpe?g|gif|webp|avif|woff2?|otf|ttf|webmanifest|wasm)$/iu;
const sources = (base: string): Map<string, string> => {
  const found = new Map<string, string>();
  const add = (path: string) => found.set(path, createHash("sha256").update(readFileSync(join(base, path))).digest("hex"));
  for (const path of explicitInputs) if (existsSync(join(base, path))) add(path);
  const walk = (folder: string): void => {
    for (const entry of readdirSync(join(base, folder), { withFileTypes: true })) {
      const path = `${folder}/${entry.name}`;
      if (entry.isDirectory()) { if (!["node_modules", "target", "dist", ".cache", "🤖️generated"].includes(entry.name) && !entry.name.startsWith("🧪") && !path.endsWith("📤️distribution/release")) walk(path); }
      else if (frontendInput.test(entry.name) && !/\.test\./u.test(entry.name)) add(path);
    }
  };
  for (const root of roots) if (existsSync(join(base, root))) walk(root);
  return found;
};
const digest = (rows: Map<string, string>) => createHash("sha256").update([...rows].sort().map(([path, sha]) => `${sha} ${path}\n`).join("")).digest("hex");
const difference = (left: Map<string, string>, right: Map<string, string>) => [...new Set([...left.keys(), ...right.keys()])].filter((path) => left.get(path) !== right.get(path)).sort();
const option = (name: string) => process.argv.find((value) => value.startsWith(`--${name}=`))?.slice(name.length + 3);

const frozen = process.argv.includes("--frozen");
const live = sources(frozen ? resolve(process.argv[2]!) : process.cwd()), record = option("record"), check = option("check");
if (check) {
  const expected = new Map<string, string>(JSON.parse(readFileSync(check, "utf8")));
  const changed = difference(live, expected);
  console.log(`live ${digest(live)} recorded ${digest(expected)} differing ${changed.length}`);
  for (const path of changed.slice(0, 40)) console.log(path);
  process.exit(changed.length ? 1 : 0);
}
const snapshot = resolve(process.argv[2]!), held = sources(snapshot);
const changed = difference(live, held);
console.log(`snapshot ${held.size} files ${digest(held)}; live ${live.size} files ${digest(live)}; differing ${changed.length}`);
for (const path of changed) console.log(`${held.has(path) ? (live.has(path) ? "differs" : "snapshot-only") : "live-only"} ${path}`);
if (record) writeFileSync(record, JSON.stringify([...live]));
const provenance = option("provenance");
if (provenance) {
  const { digest: frontendSource } = JSON.parse(readFileSync(join(snapshot, ".snapshot.json"), "utf8")) as { digest?: unknown };
  const componentSource = option("component-source") ?? frontendSource;
  if (typeof componentSource !== "string" || !/^[a-f0-9]{64}$/u.test(componentSource)
    || typeof frontendSource !== "string" || !/^[a-f0-9]{64}$/u.test(frontendSource)) throw new Error("Exact managed sources are required for Raster release provenance");
  writeFileSync(provenance, JSON.stringify({ componentSource, ...(frontendSource !== componentSource ? { frontendSource } : {}), snapshotInterfaceDigest: digest(held), treeDigest: digest(live), differing: changed }));
}
