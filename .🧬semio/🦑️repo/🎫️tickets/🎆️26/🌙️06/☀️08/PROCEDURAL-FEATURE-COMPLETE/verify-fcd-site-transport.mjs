import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile, readdir, stat } from "node:fs/promises";
import { join, resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";

const cut = "fcd5b40dd5ba8ba8bd46c08aaef8dde87c05e398c85e227d89dc7d8579961edb";
const channel = 27;
const sets = { full: ["flow", "flow-extension-brep", "flow-extension-draw", "flow-extension-math", "procedural"], "2d": ["flow", "flow-extension-draw", "procedural"] };
const firstLoad = { generation2d: sets["2d"], generation3d: ["flow", "flow-extension-brep", "flow-extension-math", "procedural"] };
const hash = (bytes) => createHash("sha256").update(bytes).digest("hex");
const json = async (path) => JSON.parse(await readFile(path, "utf8"));
const safe = (path) => typeof path === "string" && path.length > 0 && !path.includes("\\") && !path.startsWith("/") && path.split("/").every((part) => part && part !== "." && part !== "..");

export function verifySelection(listing, mode = "full") {
  assert(Object.hasOwn(sets, mode), `Unknown selection ${mode}`);
  assert.equal(listing.trial, true);
  assert.equal(listing.appChannel, channel);
  assert(Array.isArray(listing.components) && Array.isArray(listing.files) && Array.isArray(listing.editors));
  assert.deepEqual(listing.components.map(({ id }) => id).sort(), sets[mode]);
  assert.deepEqual([...listing.editors].sort(), ["generation2d", "generation3d"]);
  const dirs = new Map(), files = new Map();
  for (const { id, directory } of listing.components) {
    assert(safe(directory) && !dirs.has(id) && ![...dirs.values()].includes(directory), `Unsafe or duplicate component ${id}`);
    dirs.set(id, directory);
  }
  for (const { path, bytes } of listing.files) {
    assert(safe(path) && !files.has(path) && Number.isSafeInteger(bytes) && bytes >= 0, `Unsafe or duplicate inventory ${path}`);
    files.set(path, bytes);
  }
  for (const [id, directory] of dirs) {
    assert(files.has(`${directory}/🔣️.json`) && files.has(`${directory}/🌉️bridge.js`), `Missing descriptor or bridge for ${id}`);
    assert([...files.keys()].some((path) => path.startsWith(`${directory}/`) && /\.core\.wasm(?:\.gz\.bin)?$/u.test(path)), `Missing core for ${id}`);
  }
  for (const variant of ["generation2d", "generation3d"]) {
    const enabled = variant === "generation2d" || mode === "full";
    assert.equal(listing.availability?.[variant], enabled, `Wrong ${variant} availability`);
    const paths = listing.firstLoad?.[variant];
    assert(Array.isArray(paths) && new Set(paths).size === paths.length, `Invalid ${variant} firstLoad`);
    if (!enabled) { assert.equal(paths.length, 0, `Unavailable ${variant} has firstLoad`); continue; }
    assert(paths.length > 0 && paths.every((path) => files.has(path)), `Incomplete ${variant} firstLoad inventory`);
    const engines = [...files.keys()].filter((path) => /^assets\/[^/]*flow_core[^/]*\.wasm$/u.test(path));
    assert(engines.length > 0 && engines.every((path) => paths.includes(path)), `Missing ${variant} Flow engine firstLoad`);
    for (const id of firstLoad[variant]) {
      const directory = dirs.get(id);
      assert(directory, `Missing ${variant} component ${id}`);
      const cores = [...files.keys()].filter((path) => path.startsWith(`${directory}/`) && /\.core\d*\.wasm(?:\.gz\.bin)?$/u.test(path));
      assert(cores.length > 0 && cores.every((path) => paths.includes(path)), `Missing ${variant} firstLoad cores for ${id}`);
    }
  }
  return files;
}

export function verifyBridge(id, guestChannel, bridge, expected) {
  assert.equal(guestChannel, channel, `Guest channel for ${id}`);
  assert.match(expected, /^const HOST_CHANNEL = 27;$/m);
  assert.equal(hash(bridge), hash(expected), `Captured bridge for ${id}`);
}

export function verifyShard(shard, expected) {
  assert.equal(hash(shard), hash(expected), "Captured shard worker");
}

async function main() {
  const [siteArgument, captureArgument, flag, ...extra] = process.argv.slice(2);
  assert(siteArgument && captureArgument && !extra.length && (flag === undefined || flag === "--2d"), "Pass the checked site, held fcd capture and optional --2d.");
  const mode = flag === "--2d" ? "2d" : "full", site = resolve(siteArgument), capture = resolve(captureArgument);
  const materialization = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization";
  const moduleAt = (path) => import(pathToFileURL(join(capture, materialization, path)).href);
  assert.equal((await json(join(capture, ".snapshot.json"))).digest, cut);
  const listing = await json(join(site, "🔣️site.json"));
  const files = verifySelection(listing, mode);
  for (const [path, bytes] of files) {
    const file = resolve(site, path);
    assert(file.startsWith(site + sep), `Unsafe site path ${path}`);
    const observed = await stat(file);
    assert(observed.isFile() && observed.size === bytes, `Inventory size for ${path}`);
  }
  const { pluginComponentBridgeSource } = await moduleAt("🌉️component-bridge-source/🟦️.ts");
  const { shardWorkerSource } = await moduleAt("🧵️shard-worker-source/🟦️.ts");
  const transport = [];
  for (const { id, directory } of listing.components) {
    const root = resolve(site, directory);
    assert(root.startsWith(site + sep), `Unsafe component directory for ${id}`);
    const descriptor = await json(join(root, "🔣️.json"));
    const factories = (await readdir(root)).filter((name) => name.endsWith("_component.js"));
    assert.equal(factories.length, 1, `Component factory for ${id}`);
    assert(files.has(`${directory}/${factories[0]}`), `Unlisted component factory for ${id}`);
    const bridge = await readFile(join(root, "🌉️bridge.js"));
    const expected = pluginComponentBridgeSource(factories[0].slice(0, -3));
    verifyBridge(id, descriptor.executionProtocol.appChannelVersion, bridge, expected);
    transport.push({ id, bytes: bridge.length, sha256: hash(bridge) });
  }
  const shardPath = "🔌️plugin-modules/🧵️shard/🟨️shard-worker.js";
  assert(files.has(shardPath), "Unlisted shard worker");
  const shard = await readFile(join(site, shardPath));
  verifyShard(shard, shardWorkerSource());
  console.log(JSON.stringify({ build: listing.build, snapshot: cut, channel, mode, transport, shard: { bytes: shard.length, sha256: hash(shard) } }));
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) await main();
