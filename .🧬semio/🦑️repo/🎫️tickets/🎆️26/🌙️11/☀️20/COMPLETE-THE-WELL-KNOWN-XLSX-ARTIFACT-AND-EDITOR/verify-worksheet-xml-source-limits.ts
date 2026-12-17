import { readFile } from "node:fs/promises";
import { dirname, join, relative, resolve } from "node:path";

const [ticket, standard, variant] = process.argv.slice(2);
const root = process.cwd();
const checker = await import(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts"));
const stage = join(ticket, "🗑️generated", "worksheet-xml", variant ?? "");
const changes: Record<string, { candidate: string | null }> = await Bun.file(join(stage, "paths.json")).json();
const inference = join(standard, "🧬️schema", "💡️inferences");
const ordinal = join(ticket, "🗑️generated", "ordinal-address", variant === "peer" ? "peer-stage" : "");
const overlay = new Map<string, Uint8Array | null>([
  [join(inference, "🧭️cell-address", "🦀️.rs"), await readFile(join(ordinal, "address.rs"))],
  [join(inference, "🧭️cell-address", "🧭️worksheet-identity", "🦀️.rs"), await readFile(join(ordinal, "identity.rs"))],
]);
for (const [path, { candidate }] of Object.entries(changes)) {
  const relativePath = join(...path.split("/"));
  overlay.set(relativePath, candidate === null ? null : await readFile(join(stage, "blobs", candidate)));
}
async function read(path: string) {
  const key = relative(root, path);
  if (overlay.has(key)) return overlay.get(key)!;
  return readFile(path).catch(() => null);
}

const packageDirectory = "📦️packages/🦀️rust";
const existingManifest = join(inference, packageDirectory, "Cargo.toml");
const newManifest = join(inference, "🌿️worksheet-xml", packageDirectory, "Cargo.toml");
const existing = checker.limitsReadCrateV1(root, existingManifest);
if (existing === undefined) throw new Error(`Missing exact baseline: ${existingManifest}`);
const newManifestContent = overlay.get(newManifest);
if (newManifestContent == null) throw new Error(`Missing new manifest: ${newManifest}`);
const declared = Bun.TOML.parse(new TextDecoder().decode(newManifestContent)) as {
  package: { name: string };
  lib: { path: string };
  dependencies: Record<string, unknown>;
};
const library = resolve(root, dirname(newManifest), declared.lib.path);
const leaf = {
  name: declared.package.name,
  manifest: newManifest,
  entries: [{ kind: "lib" as const, path: library }, { kind: "lib-test" as const, path: library }],
  boundary: checker.limitsBoundaryV1(undefined),
  features: [],
  dependencies: Object.keys(declared.dependencies).length,
};
const summarize = (c: NonNullable<Awaited<ReturnType<typeof checker.limitsMeasureCrateV1>>>) =>
  ({ files: c.physical.files.value, bytes: c.physical.bytes.value, lines: c.lines });
const expectations = [...Object.entries(changes).filter(([path, value]) => path.endsWith(".rs") && value.candidate !== null)]
  .map(([path]) => path);
const result = [];
for (const [platform, architecture] of [["darwin", "arm64"], ["linux", "x64"], ["win32", "x64"]] as const) {
  for (const crate of [existing, leaf]) {
    const measured = await checker.limitsMeasureCrateV1(root, crate, { read, platform, architecture });
    if (measured === undefined) throw new Error(`Empty source closure: ${crate.name}`);
    const excess = checker.limitsExcessV1(crate, measured);
    if (excess.length !== 0) throw new Error(`${crate.name} exceeds ${excess.join(", ")}`);
    for (const path of expectations.filter((path) => path.includes("/🌿️worksheet-xml/"))) {
      if (measured.members.has(path) !== (crate === leaf)) throw new Error(`Wrong ownership of ${path}`);
    }
    result.push({ platform, crate: crate.name, ...summarize(measured) });
  }
}
console.log(JSON.stringify(result));
