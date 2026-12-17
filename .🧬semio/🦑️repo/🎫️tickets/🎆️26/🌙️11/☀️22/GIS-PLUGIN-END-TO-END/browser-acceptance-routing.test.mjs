import assert from "node:assert/strict";
import { test } from "node:test";
import { readFile } from "node:fs/promises";
import { SourceTextModule, SyntheticModule, createContext } from "node:vm";
import * as url from "node:url";
import * as path from "node:path";
import { acceptanceDemoUrlV1, shellAcceptanceStagesV1 } from "./supervisor.mjs";

const entry = new URL("./browser-acceptance.mjs", import.meta.url);
async function routed(stage, value, mapValue) {
  const starts = [], env = { SEMIO_GIS_ACCEPTANCE_BASE_URL: "http://127.0.0.1:6070/", SEMIO_GIS_TERRAIN_ARCHIVE: value, SEMIO_GIS_MAP_ARCHIVE: mapValue }, process = { env, argv: ["node", "browser-acceptance.mjs", stage], exitCode: 0 };
  const context = createContext({ URL, AbortSignal, process, fetch: async () => ({ ok: true, body: { cancel: async () => {} } }), console: { log: value => starts.push(JSON.parse(value)), error: error => { throw error; } } });
  const modules = {
    "./supervisor.mjs": { acceptanceDemoUrlV1 },
    "./terrain-failure-hold.mjs": { holdFailedTerrainStage: async () => {} },
    "node:url": url,
    "node:path": path,
  };
  const synthetic = async exports => { const module = new SyntheticModule(Object.keys(exports), function () { for (const [key, value] of Object.entries(exports)) this.setExport(key, value); }, { context }); await module.link(() => {}); await module.evaluate(); return module; };
  const module = new SourceTextModule(await readFile(entry, "utf8"), { context, identifier: entry.href, initializeImportMeta: meta => { meta.url = entry.href; }, importModuleDynamically: async () => synthetic({}) });
  await module.link(specifier => synthetic(modules[specifier]));
  await module.evaluate();
  assert.equal(process.exitCode, 0);
  return starts.filter(row => row.event === "start").map(row => row.args);
}

test("The signed shell always verifies Terrain strokes while archive verification is opt-in", async () => {
  assert.deepEqual((await routed("shell", "1"))[0].slice(1), ["--exchange", "--strokes", "--capture-map-viewer", "--terrain-archive"]);
  assert.deepEqual((await routed("shell", "0"))[0].slice(1), ["--exchange", "--strokes", "--capture-map-viewer"]);
  assert.deepEqual((await routed("shell-terrain-archive", "0"))[0].slice(1), ["--exchange", "--terrain-archive"]);
  for (const stage of ["shell-first", "shell-map", "shell-index", "gis2d", "gis3d", "gis3d-deep"]) for (const args of await routed(stage, "1")) assert(!args.includes("--terrain-archive"), stage);
});

test("Signed completion requires both archive imports without environment flags", async () => {
  assert.deepEqual(shellAcceptanceStagesV1(true), ["shell-first", "shell-archives", "shell-index"]);
  assert.deepEqual(shellAcceptanceStagesV1(false), ["shell-first", "shell", "shell-index"]);
  for (const value of [undefined, "0", "1"]) for (const mapValue of [undefined, "0", "1"]) {
    const args = (await routed("shell-archives", value, mapValue))[0].slice(1);
    assert.deepEqual(args, ["--exchange", "--strokes", "--capture-map-viewer", "--terrain-archive", "--map-archive"]);
  }
});

test("GIS acceptance uses the announced origin for the demo", () => {
  for (const kind of ["gis2d", "gis3d"]) {
    assert.equal(acceptanceDemoUrlV1(kind, "http://127.0.0.1:8171/"), "http://127.0.0.1:8171/?example=demo");
    for (const origin of [undefined, "http://127.0.0.1/", "http://0.0.0.0:8171/", "https://127.0.0.1:8171/", "http://127.0.0.1:8171/a", "http://u@127.0.0.1:8171/", "http://127.0.0.1:8171/?mode=old"]) {
      assert.throws(() => acceptanceDemoUrlV1(kind, origin));
    }
  }
});
