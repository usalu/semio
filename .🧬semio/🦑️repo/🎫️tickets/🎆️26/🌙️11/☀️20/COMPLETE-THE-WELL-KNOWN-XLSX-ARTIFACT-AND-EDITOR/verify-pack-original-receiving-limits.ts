import { readFile } from "node:fs/promises";
import { dirname, join, relative, resolve } from "node:path";

const [ticket] = process.argv.slice(2);
const root = process.cwd();
const check = await import(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts"));
const generated = join(ticket, "🗑️generated");
const pd = join(generated, "pd");
const boundary = join(generated, "pack-receiving");
const base = "🧰️framework/🔨️modules/🎒️pack/🔤️json";
const receiving = join(base, "📥️decode/🧳️receiving");
const facadeManifest = join(base, "📦️packages/🦀️rust/Cargo.toml");
const ownedManifest = join(receiving, "📦️packages/🦀️rust/Cargo.toml");
const baseline = check.limitsReadCrateV1(root, facadeManifest);
if (baseline === undefined) throw new Error(facadeManifest);
const originalStages = (await Bun.file(join(pd, "stage.json")).json()).bases;
const overlay = new Map<string, Uint8Array>();
for (const path of Object.keys(originalStages)) overlay.set(path, await readFile(join(pd, "tree", path)));
const updated: Record<string, { candidate: string }> = await Bun.file(join(boundary, "paths.json")).json();
for (const [path, { candidate }] of Object.entries(updated)) {
  overlay.set(join(...path.split("/")), await readFile(join(boundary, candidate)));
}
async function read(path: string) {
  return overlay.get(relative(root, path)) ?? readFile(path).catch(() => null);
}
function parse(path: string) {
  const raw = overlay.get(path);
  if (raw === undefined) throw new Error(path);
  return Bun.TOML.parse(new TextDecoder().decode(raw)) as {
    package: { name: string };
    lib: { path: string };
    test?: { name: string; path: string }[];
    dependencies: Record<string, unknown>;
  };
}
const owned = parse(ownedManifest);
const facade = parse(facadeManifest);
const privateLaw = owned.test?.find((test) => test.name === "original-json-owner");
if (!privateLaw || facade.test?.some((test) => test.name === privateLaw.name)) throw new Error("Ambiguous private test ownership");
const library = resolve(root, dirname(ownedManifest), owned.lib.path);
const testPath = resolve(root, dirname(ownedManifest), privateLaw.path);
const ownership = {
  name: owned.package.name,
  manifest: ownedManifest,
  entries: [{ kind: "lib" as const, path: library }, { kind: "lib-test" as const, path: library }, { kind: "test" as const, path: testPath }],
  boundary: check.limitsBoundaryV1(undefined),
  features: [],
  dependencies: Object.keys(owned.dependencies).length,
};
const facadeCrate = { ...baseline, entries: baseline.entries.filter((target) => target.path !== testPath) };
const results = [];
for (const [platform, architecture] of [["darwin", "arm64"], ["linux", "x64"], ["win32", "x64"]] as const) {
  for (const crate of [facadeCrate, ownership]) {
    const measured = await check.limitsMeasureCrateV1(root, crate, { read, platform, architecture });
    if (measured === undefined) throw new Error(`Missing exact closure ${crate.name}`);
    const receivingSources = [join(receiving, "🦀️.rs"), relative(root, testPath)];
    for (const path of receivingSources) {
      if (measured.members.has(path) !== (crate === ownership)) throw new Error(`Misplaced receiving source ${path}`);
    }
    const excess = check.limitsExcessV1(crate, measured);
    if (excess.length !== 0) throw new Error(`${crate.name} exceeds ${excess.join(", ")}`);
    results.push({ platform, crate: crate.name, files: measured.physical.files.value,
      bytes: measured.physical.bytes.value, lines: measured.lines });
  }
}
console.log(JSON.stringify(results));
