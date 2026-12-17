import { readFile } from "node:fs/promises";
import { dirname, join, relative, resolve } from "node:path";

const [ticket, standard, variant] = process.argv.slice(2);
const root = process.cwd();
const check = await import(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts"));
const stage = join(ticket, "🗑️generated", "xlsx-base-owners", variant);
const changes: Record<string, { base: string | null; candidate: string | null }> = await Bun.file(join(stage, "paths.json")).json();
const overlay = new Map<string, Uint8Array | null>();
for (const [path, { candidate }] of Object.entries(changes)) {
  overlay.set(join(...path.split("/")), candidate === null ? null : await readFile(join(stage, candidate)));
}
async function read(path: string) {
  const relativePath = relative(root, path);
  if (overlay.has(relativePath)) return overlay.get(relativePath)!;
  return readFile(path).catch(() => null);
}
function parse(path: string) {
  const bytes = overlay.get(path);
  if (bytes == null) throw new Error(`Missing exact manifest: ${path}`);
  return Bun.TOML.parse(new TextDecoder().decode(bytes)) as {
    package: { name: string };
    lib: { path: string };
    dependencies: Record<string, unknown>;
    workspace?: { members: string[] };
  };
}
const packages = join("📦️packages", "🦀️rust", "Cargo.toml");
const existing = join(standard, packages);
const base = check.limitsReadCrateV1(root, existing);
if (base === undefined) throw new Error(existing);
const baseManifest = parse(existing);
const workspaceManifest = [...overlay.keys()].find((key) => key.endsWith("/📕️xlsx/Cargo.toml"));
if (!workspaceManifest) throw new Error("Missing XLSX workspace manifest");
const workspace = parse(workspaceManifest).workspace;
if (!workspace) throw new Error("Missing XLSX workspace");
const leafRoots = Object.entries(changes)
  .filter(([path, value]) => path.endsWith("Cargo.toml") && value.base === null && value.candidate !== null)
  .map(([path]) => join(...path.split("/")));
const owners = leafRoots.map((manifest) => {
  const leaf = parse(manifest);
  if (!workspace.members.includes(relative(dirname(workspaceManifest), dirname(manifest)))) {
    throw new Error(`Unregistered leaf: ${manifest}`);
  }
  if (!(leaf.package.name in baseManifest.dependencies) || base.name in leaf.dependencies) {
    throw new Error(`Invalid dependency direction: ${leaf.package.name}`);
  }
  const library = resolve(root, dirname(manifest), leaf.lib.path);
  return {
    name: leaf.package.name,
    manifest,
    entries: [{ kind: "lib" as const, path: library }, { kind: "lib-test" as const, path: library }],
    boundary: check.limitsBoundaryV1(undefined),
    features: [],
    dependencies: Object.keys(leaf.dependencies).length,
  };
});
const expectedPaths = new Map<string, string>([
  [join(standard, "👁️viewer", "🦀️.rs"), "semio-s-artifact-stdio-xlsx-base-viewer"],
  [join(standard, "👁️viewer", "🎭️modes", "👁️view", "🪟️windows", "🪟️main", "🧪️tests", "🔬️unit", "🦀️.rs"), "semio-s-artifact-stdio-xlsx-base-viewer"],
  [join(standard, "✏️editor", "🧭️edit-rules", "🦀️.rs"), "semio-s-artifact-stdio-xlsx-base-workbook-edit"],
  [join(standard, "✏️editor", "🎮️commands", "workbook.rs"), "semio-s-artifact-stdio-xlsx-base-workbook-edit"],
  [join(standard, "✏️editor", "📋️clipboard", "copy-packet.rs"), base.name],
]);
const rows = [];
for (const [platform, architecture] of [["darwin", "arm64"], ["linux", "x64"], ["win32", "x64"]] as const) {
  for (const crate of [base, ...owners]) {
    const measured = await check.limitsMeasureCrateV1(root, crate, { read, platform, architecture });
    if (measured === undefined) throw new Error(`Missing ${crate.name}`);
    const excess = check.limitsExcessV1(crate, measured);
    if (excess.length !== 0) throw new Error(`${crate.name} exceeds ${excess}`);
    for (const [path, owner] of expectedPaths) {
      if (measured.members.has(path) !== (owner === crate.name)) {
        throw new Error(`Unexpected source ownership of ${path}: ${crate.name}`);
      }
    }
    rows.push({platform, crate: crate.name, files: measured.physical.files.value,
      bytes: measured.physical.bytes.value, lines: measured.lines});
  }
}
console.log(JSON.stringify(rows));
