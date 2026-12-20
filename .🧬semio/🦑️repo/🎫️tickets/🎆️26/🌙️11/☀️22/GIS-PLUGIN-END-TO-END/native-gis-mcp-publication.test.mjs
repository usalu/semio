import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { after, test } from "node:test";
import { mkdirSync, mkdtempSync, rmSync, utimesSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { nativeGisPublicationBacking, nativeGisPublicationPaths, observeNativeGisPublication } from "./native-gis-mcp-publication.mjs";

import { readNativeGisPublicationOnce } from "./verify-gis-mcp-after-publication.mjs";

const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
mkdirSync(generated, { recursive: true });
const folder = mkdtempSync(join(generated, "native-publication-fixture-"));
after(() => rmSync(folder, { recursive: true, force: true }));

const schema = "semio.cargo.binary-sources/v1";
const cases = [
  ["fresh owner receipt", ["icon", "jobs", "binary", "dependency"], null, true],
  ["modified transitive source", ["icon", "jobs", "binary", "dependency"], "dependency", false],
  ["modified current gateway source", ["icon", "jobs", "binary", "dependency"], "jobs", false],
  ["receipt missing the linked icon source", ["jobs", "binary", "dependency"], null, false],
  ["receipt missing the linked gateway source", ["icon", "binary", "dependency"], null, false],
  ["missing executable", ["icon", "jobs", "dependency"], null, false],
  ["missing transitive source", ["icon", "jobs", "binary"], null, false],
];

for (const [name, existing, modified, accepted] of cases) test(name, () => {
  const root = mkdtempSync(join(folder, "case-"));
  const file = name => join(root, name);
  const before = new Date("2026-12-01T10:00:00Z");
  const builtAtMs = before.getTime() + 10_000;
  for (const name of existing) {
    writeFileSync(file(name), name);
    const time = name === modified ? new Date(builtAtMs + 10_000) : before;
    utimesSync(file(name), time, time);
  }
  const sources = [...existing.filter(name => name !== "binary")];
  if (name === "missing transitive source") sources.push("dependency");
  writeFileSync(file("receipt"), JSON.stringify({ schema, builtAtMs, sources: sources.map(file) }));
  assert.deepEqual(observeNativeGisPublication(file("binary"), file("receipt"), [file("icon"), file("jobs")]), accepted ? { kind: "current-mcp-publication", builtAtMs } : null);
});

test("publication path follows the relocated manifest and platform", () => {
  const backing = resolve(folder, "backing");
  const manifests = [resolve(folder, "first", "Cargo.toml"), resolve(folder, "second", "Cargo.toml")];
  const paths = manifests.map(manifest => nativeGisPublicationPaths(backing, manifest, "win32"));
  for (const [index, manifest] of manifests.entries()) {
    const key = createHash("sha256").update(manifest).digest("hex").slice(0, 20);
    const directory = join(backing, "published", key, "prototype");
    assert.deepEqual(paths[index], { binary: join(directory, "semio-os-mcp.exe"), receipt: join(directory, "semio-os-mcp.sources.json") });
  }
  assert.notEqual(paths[0].receipt, paths[1].receipt);
});

test("reports a direct bounded publication observation without launching repo again", async () => {
  const receipt = join(folder, "observed.sources.json");
  const observed = { kind: "current-mcp-publication", builtAtMs: 1797120000000, receipt };
  const actual = await readNativeGisPublicationOnce(async (binary, args, options) => {
    assert.equal(binary, process.execPath);
    assert.equal(args[0], "--experimental-transform-types");
    assert(args[1].endsWith("native-gis-mcp-publication.mjs"));
    assert.equal(options.timeout, 4500);
    assert.equal(options.killSignal, "SIGKILL");
    return { stdout: JSON.stringify(observed) + "\n" };
  });
  assert.deepEqual(actual, observed);
  assert.equal(await readNativeGisPublicationOnce(async () => ({ stdout: "" })), null);
  const timeout = Object.assign(new Error("timeout"), { killed: true });
  assert.equal(await readNativeGisPublicationOnce(async () => { throw timeout; }), null);
  await assert.rejects(readNativeGisPublicationOnce(async () => ({ stdout: '{"kind":"current-mcp-publication","builtAtMs":"unknown","receipt":"x"}' })), /Invalid native GIS publication/);
});

test("publication observation reads the declared machine-state backing", async () => {
  const name = "SEMIO_MACHINE_STATE_DIRECTORY";
  const previous = process.env[name];
  const state = resolve(generated, "state");
  process.env[name] = state;
  try {
    await readNativeGisPublicationOnce(async (_binary, args) => {
      assert.equal(args[2], join(state, "b", "r", "m"));
      return { stdout: "" };
    });
  } finally {
    if (previous === undefined) delete process.env[name];
    else process.env[name] = previous;
  }
});

test("publication observation follows the adopted compiler store on Darwin", async () => {
  const ordinary = resolve(folder, "ordinary");
  const adopted = resolve(folder, "adopted");
  const workspace = resolve(folder, "checkout");
  const expectWorkspace = async actual => {
    assert.equal(actual, workspace);
    return { root: adopted };
  };
  assert.equal(await nativeGisPublicationBacking(ordinary, { workspace, platform: "darwin", findDarwinPlacement: expectWorkspace }), adopted);
  assert.equal(await nativeGisPublicationBacking(ordinary, { workspace, platform: "darwin", findDarwinPlacement: async () => undefined }), ordinary);
  for (const platform of ["linux", "win32"]) {
    assert.equal(await nativeGisPublicationBacking(ordinary, { workspace, platform, findDarwinPlacement: async () => assert.fail("non-Darwin lookup") }), ordinary);
  }
});
