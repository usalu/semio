/** 🧰️ Loads the bundled Puzzle Board factory and the declared renderer assets without a listener. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { writeSync } from "node:fs";
import { resolve, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { RUNTIME_ASSET_CHANNELS } from "../../../../../../../🧰️framework/🔨️modules/🖼️canvas/🔌️runtime-assets/🟦️.ts";

const [bundleArg, boardArg] = process.argv.slice(2);
assert(bundleArg && boardArg);
const bundle = resolve(bundleArg);
const origin = new URL("https://puzzle.test/");
Object.defineProperty(globalThis, "location", { value: origin, configurable: true });
const catalog = new Map(RUNTIME_ASSET_CHANNELS.flatMap(({ route, directory, files }) =>
  files.map(file => [new URL(`${route}/${encodeURIComponent(file)}`, origin).href, resolve(directory, file)] as const)));
const assetRequests = new Set<string>();
let wasmLoads = 0;
globalThis.fetch = async input => {
  const url = new URL(input instanceof Request ? input.url : String(input));
  if (url.protocol === "file:") {
    const file = fileURLToPath(url);
    assert(file.startsWith(join(bundle, "assets", "semio_puzzle_bg-")) && file.endsWith(".wasm"));
    wasmLoads++;
    return new Response(await readFile(file), { headers: { "content-type": "application/wasm" } });
  }
  const path = catalog.get(url.href);
  assert(path, url.href);
  assetRequests.add(url.href);
  return new Response(await readFile(path));
};

const { PUZZLE_BOARD_SESSION_FACTORIES: factories } = await import(pathToFileURL(join(bundle, "board.mjs")).href);
const expected = [2, 5].flatMap(dimension =>
  ["editor", "viewer"].map(role => `s.puzzle.puzzle${dimension}d@1/*#${role}`));
assert.deepEqual(factories.map((factory: { appId: string }) => factory.appId), expected);
const snapshot = await readFile(boardArg, "utf8");
const sessions = [];
try {
  for (const factory of factories) {
    assert.equal(factory.pluginId, "puzzle");
    assert.equal(factory.kind, "board-2d");
    const session = await factory.create();
    sessions.push(session);
    assert(session.loadBoardSnapshotJson(snapshot), factory.appId);
  }
  assert.equal(new Set(sessions).size, expected.length);
  assert.equal(wasmLoads, 1);
  assert.deepEqual(assetRequests, new Set(catalog.keys()));
} finally {
  for (const session of sessions) session.free();
}
writeSync(1, `Four production Board factories loaded the bundled WASM once, delivered ${catalog.size} runtime assets, and opened distinct sessions\n`);
