import { readFile } from "node:fs/promises";
import { basename, dirname, join, relative, resolve } from "node:path";
import { cargoSourceBoundaryExcessV1, effectiveCargoSourceBoundaryV1, type CargoSourceBoundaryPolicyV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts";
import { createRustSourceAnalysisV1, readRustSourceClosureV1, rustSourceCountsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

const family = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base";
const [checkout, ...selected] = process.argv.slice(2);
if (!checkout) throw Error("Provide an absolute checkout or a checkout relative to the repository.");
const root = resolve(checkout);
const xlsx = join(root, family);
const lock = await readFile(join(root, "🌎️hub/🧩️compositions/📋️forms/Cargo.lock"), "utf8");
const packages = new Set([...lock.matchAll(/^name = "([^"]+)"$/gmu)].map(match => match[1]));
const policy = (JSON.parse(await readFile(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json"), "utf8")) as {
  storage: { sourceBoundary: CargoSourceBoundaryPolicyV1 };
}).storage.sourceBoundary;
const cfg = ["target_arch=wasm32", "target_os=wasi", "target_env=p2", "target_family=wasm", "target_vendor=unknown", "target_endian=little", "target_pointer_width=32", "panic=abort"];
const analysis = createRustSourceAnalysisV1();
const glob = new Bun.Glob("**/Cargo.toml");
let findings = 0;
let visited = 0;
for (const child of [...glob.scanSync({ cwd: xlsx })].sort()) {
  const manifest = join(xlsx, child);
  const toml = Bun.TOML.parse(await readFile(manifest, "utf8")) as {
    package?: { name?: string; metadata?: { semio?: object } };
    lib?: { name?: string; path?: string };
  };
  if (!toml.package?.name || !toml.lib) continue;
  const name = toml.package.name;
  if (selected.length ? !selected.includes(name) : !packages.has(name)) continue;
  visited++;
  const entry = join(dirname(manifest), toml.lib.path ?? "src/lib.rs");
  const generated: string[] = [];
  try {
    const closure = await readRustSourceClosureV1([entry], root, cfg, async file => {
      try { return await readFile(file); }
      catch (error) {
        if ((error as NodeJS.ErrnoException).code === "ENOENT") return null;
        throw error;
      }
    }, {
      manifestDirectory: dirname(manifest),
      generated(file) { generated.push(basename(file)); },
      compilerGenerated(path) { generated.push(path); },
    }, analysis);
    const counts = rustSourceCountsV1(closure);
    const limits = effectiveCargoSourceBoundaryV1(policy, undefined, {
      manifest: relative(root, manifest).split("\\").join("/"),
      packageName: name,
      target: toml.lib.name ?? name.replaceAll("-", "_"),
      kind: "library",
    });
    const exceeded = cargoSourceBoundaryExcessV1(limits, counts);
    if (exceeded.length) findings++;
    if (selected.length || exceeded.length || generated.length || counts.bytes >= 240000 || counts.lines >= 3600) {
      console.log(JSON.stringify({ name, counts, limits, exceeded, generated: [...new Set(generated)] }));
    }
  } catch (error) {
    findings++;
    console.log(JSON.stringify({ name, diagnostic: String(error) }));
  }
}
console.log(JSON.stringify({ visited, findings, workspace: root, scope: "authored source only" }));
if (!visited || findings) process.exitCode = 1;
