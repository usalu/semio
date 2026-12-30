import assert from "node:assert/strict";
import { browserReceiptUrlV1 } from "./bim-site-route.mjs";

/** 🧭 Resolves the exact browser-observed resources from the verified module tree. */
export function browserResourcePathsV1(route) {
  const receipt = decodeURIComponent(new URL(browserReceiptUrlV1("http://localhost", route)).pathname);
  const module = receipt.slice(0, -"🧾️receipt.json".length), tree = module.slice(0, -"🏬️bim/".length);
  return { module, receipt, manifest: module + "🔣️.json", bridge: module + "🌉️bridge.js", shard: tree + "🧵️shard/🟨️shard-worker.js" };
}

/** 🔎️ Requires the browser itself to have fetched each exact asset successfully. */
export function requireBrowserResourcesV1(responses, paths, cores) {
  assert.ok(Array.isArray(cores) && cores.length > 0, "No expected BIM cores");
  for (const path of [paths.manifest, paths.bridge, ...cores, paths.shard]) {
    assert.ok(responses.has(path), `Missing browser response for ${path}`);
    assert.equal(responses.get(path), 200, `Failed browser response for ${path}`);
  }
}

/** 🧾 Reads the exact core names from the verified component transpile receipt. */
export function browserCoreNamesV1(receipt, componentSha256) {
  assert.ok(Array.isArray(receipt?.transpile?.files), "Missing transpile files");
  if (componentSha256 !== undefined) assert.equal(receipt.rawComponentSha256, componentSha256, "Transpile component differs");
  const cores = receipt.transpile.files.map(file => file?.path).filter(path => typeof path === "string" && path.endsWith(".wasm"));
  assert.ok(cores.length > 0 && new Set(cores).size === cores.length && cores.every(path => /^(?!\.)(?!.*(?:^|\/)\.\.?\/)[^?#\\]+\.core\d*\.wasm$/u.test(path) && !path.startsWith("/")), "Invalid transpile core paths");
  return cores;
}
