import assert from "node:assert/strict";
import { rename, writeFile } from "node:fs/promises";
import { join } from "node:path";

type Package = { name: string; version: string; source?: string; checksum?: string; dependencies?: string[] };
type Lock = { version: number; package: Package[] };
const generated = join(import.meta.dirname, "🗑️generated");
const previous = join(generated, "jm", "tree");
const current = join(generated, "jn", "tree");
const jack = "✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack";
const lsp = join(jack, "🔨️modules", "🧠️lsp", "Cargo.lock");
const mode = process.argv[2];
assert.ok(mode === undefined || mode === "--install-fallback");
const replacement = join(generated, "jn-lsp-Cargo.lock");
const staged = join(current, lsp);
const digest = (bytes: Uint8Array) => new Bun.CryptoHasher("sha256").update(bytes).digest("hex");
let refreshed: Uint8Array | undefined;
if (mode) {
  const receipt = await Bun.file(join(generated, "jn-lsp-lock-receipt.json")).json();
  const definition = await Bun.file(join(generated, "jn", "stage.json")).bytes();
  assert.equal(receipt.stage, digest(definition));
  assert.equal(receipt.seed, digest(await Bun.file(staged).bytes()));
  assert.deepEqual(receipt.registryChanges, []);
  refreshed = await Bun.file(replacement).bytes();
  assert.equal(receipt.candidate, digest(refreshed));
}
const owner = "semio-framework-value-native-owned";
const dependency = "semio-framework-value-shared-utf8";
const read = async (path: string) => Bun.TOML.parse(await Bun.file(path).text()) as Lock;
const key = (entry: Package) => JSON.stringify([entry.name, entry.version, entry.source ?? ""]);
const registry = (lock: Lock) => lock.package.filter(entry => entry.source)
  .map(entry => JSON.stringify([key(entry), entry.checksum])).sort();
for (const lock of ["🧰️framework/Cargo.lock", join(jack, "Cargo.lock"), lsp]) {
  const afterPath = mode && lock === lsp ? replacement : join(current, lock);
  const [before, after] = await Promise.all([read(join(previous, lock)), read(afterPath)]);
  assert.equal(after.version, before.version, lock);
  assert.equal(new Set(after.package.map(key)).size, after.package.length, lock);
  const old = new Map(before.package.map(entry => [key(entry), JSON.stringify(entry)]));
  const next = new Map(after.package.map(entry => [key(entry), JSON.stringify(entry)]));
  const changes = [...new Set([...old.keys(), ...next.keys()])].filter(name => old.get(name) !== next.get(name));
  const oldRegistry = new Set(registry(before));
  const newRegistry = new Set(registry(after));
  const registryChanges = [...new Set([...oldRegistry, ...newRegistry])].filter(pin =>
    oldRegistry.has(pin) !== newRegistry.has(pin));
  console.log(JSON.stringify({ lock, changedPackages: changes, registryChanges }));
  assert.deepEqual(registryChanges, [], "Review package versions and registry checksums before landing");
  if (lock === lsp) {
    const [oldOwner, nextOwner] = [before, after].map(value => value.package.find(entry => entry.name === owner));
    assert.ok(oldOwner && !oldOwner.dependencies?.includes(dependency));
    assert.ok(nextOwner?.dependencies?.includes(dependency), "The isolated LSP lock needs the current owned-value dependency");
  }
}
if (refreshed) {
  const temporary = join(generated, "jn-lsp-install.lock");
  await writeFile(temporary, refreshed, { flag: "wx" });
  await rename(temporary, staged);
  assert.equal(digest(await Bun.file(staged).bytes()), digest(refreshed));
}
