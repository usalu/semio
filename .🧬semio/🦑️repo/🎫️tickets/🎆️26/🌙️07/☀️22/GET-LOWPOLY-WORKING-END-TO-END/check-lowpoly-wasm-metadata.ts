import assert from "node:assert/strict";
import { existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";

const [checkout, lane, generated, ...selection] = process.argv.slice(2);
assert(checkout && lane && generated, "Expected checkout, compiler lane and output directory");
const output = resolve(generated, "lowpoly-metadata");
mkdirSync(output, { recursive: true });

const manifests = selection.length ? selection : [
  "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/📦️packages/🦀️rust/Cargo.toml",
  "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml",
  "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/📦️packages/🦀️rust/Cargo.toml",
  "🌎️hub/🧩️compositions/💠️lowpoly/📦️packages/🦀️rust/Cargo.toml",
  "🌎️hub/🧩️compositions/💠️lowpoly/🧩️component/📦️packages/🦀️rust/Cargo.toml"
];
const wasmBuild = join(lane, "wasm32-wasip2", "release", "build");
const hostBuild = join(lane, "release", "build");
const currentHostBuild = process.env.SEMIO_LOWPOLY_METADATA_HOST_LANE
  ? join(process.env.SEMIO_LOWPOLY_METADATA_HOST_LANE, "release", "build")
  : hostBuild;
const search = new Set([output]);

for (const base of new Set([wasmBuild, currentHostBuild, hostBuild])) {
  if (!existsSync(base)) continue;
  for (const name of readdirSync(base)) {
    const packagePath = join(base, name);
    for (const key of readdirSync(packagePath)) {
      const artifactDirectory = join(packagePath, key, "out");
      if (existsSync(artifactDirectory)) search.add(artifactDirectory);
    }
  }
}

type Dependency = { package?: string; optional?: boolean; workspace?: boolean };
type Manifest = {
  package: { name: string; description?: string; workspace?: string };
  lib: { path: string };
  dependencies?: Record<string, Dependency | string>;
  features?: Record<string, string[]>;
};

const compiled = new Map<string, { target: string; path: string }>();

function artifactFor(name: string) {
  const built = compiled.get(name);
  if (built) return built;
  for (const [base, extension] of [[wasmBuild, "rmeta"], [currentHostBuild, "dylib"], [hostBuild, "dylib"]]) {
    const directory = join(base!, name);
    if (!existsSync(directory)) continue;
    const matches = readdirSync(directory).flatMap(key => {
      const out = join(directory, key, "out");
      if (!existsSync(out)) return [];
      const suffix = `-${key}.${extension}`;
      return readdirSync(out).filter(file => file.startsWith("lib") && file.endsWith(suffix))
        .map(file => ({ target: file.slice(3, -suffix.length), path: join(out, file) }));
    });
    assert(matches.length <= 1, `Multiple compiler artifacts for ${name}`);
    if (matches[0]) return matches[0];
  }
  throw new Error(`Missing compiler artifact for ${name}`);
}

for (const relativeManifest of manifests) {
  const manifestPath = join(checkout, relativeManifest);
  const manifest = Bun.TOML.parse(readFileSync(manifestPath, "utf8")) as Manifest;
  const packageName = manifest.package.name;
  const crateName = packageName.replaceAll("-", "_");
  const edition = "2021";
  const metadata = join(output, `lib${crateName}.rmeta`);
  const response = join(output, `${crateName}.args`);
  assert.equal((manifest.features?.default ?? []).length, 0, "Default feature resolution required");
  const workspaceManifest = manifest.package.workspace
    ? resolve(dirname(manifestPath), manifest.package.workspace, "Cargo.toml")
    : undefined;
  const shared = workspaceManifest && existsSync(workspaceManifest)
    ? (Bun.TOML.parse(readFileSync(workspaceManifest, "utf8")) as { workspace?: { dependencies?: Record<string, Dependency | string> } }).workspace?.dependencies
    : undefined;
  const dependencies = [];
  for (const [alias, declaration] of Object.entries(manifest.dependencies ?? {})) {
    if (typeof declaration !== "string" && declaration.optional) continue;
    const definition = typeof declaration !== "string" && declaration.workspace ? shared?.[alias] : declaration;
    const name = typeof definition === "object" ? definition.package ?? alias : alias;
    const artifact = artifactFor(name);
    const extern = alias === name ? artifact.target : alias.replaceAll("-", "_");
    dependencies.push("--extern", `${extern}=${artifact.path}`);
  }
  writeFileSync(response, [
    "--target", "wasm32-wasip2", `--edition=${edition}`, "--crate-type=lib",
    "--crate-name", crateName, `--emit=metadata=${metadata}`,
    ...dependencies, ...[...search].map(d => `-Ldependency=${d}`),
    resolve(dirname(manifestPath), manifest.lib.path),
  ].join("\n") + "\n");
  const command = Bun.spawnSync([
    "repo", "tools", "exec", "--light", "rustup", "--",
    "run", "nightly-2026-07-20", "rustc", `@${response}`,
  ], {
    env: { ...process.env, CARGO_MANIFEST_DIR: dirname(manifestPath), CARGO_PKG_NAME: packageName,
      CARGO_PKG_VERSION: "0.1.0", CARGO_PKG_DESCRIPTION: manifest.package.description ?? "" },
    stdout: "inherit", stderr: "inherit",
  });
  assert.equal(command.exitCode, 0, packageName);
  compiled.set(packageName, { target: crateName, path: metadata });
  console.log(`Verified ${packageName}`);
}
