import assert from "node:assert/strict";

export function siteModuleRouteV1(manifest) {
  assert.ok(Array.isArray(manifest?.trees) && manifest.trees.every(tree => typeof tree === "string"), "Invalid release trees");
  const candidates = manifest.trees.filter(tree => tree.includes("🔌️plugin-modules"));
  assert.equal(candidates.length, 1, "Expected one plugin modules tree");
  assert.match(candidates[0], /^\/🔌️plugin-modules\.[0-9a-f]{16}\/$/u, "Invalid plugin modules tree");
  return candidates[0] + "🏬️bim/";
}

export async function siteReleaseV1(home, signal) {
  const timeout = AbortSignal.timeout(10000);
  const response = await fetch(new URL("/release.json", home), { cache: "no-store", signal: signal ? AbortSignal.any([signal, timeout]) : timeout });
  if (response.status === 404) return { route: "/🔌️plugin-modules/🏬️bim/", text: null };
  assert.equal(response.status, 200, "Cannot read site release");
  const text = await response.text();
  return { route: siteModuleRouteV1(JSON.parse(text)), text };
}

/** 🧾 Resolves the smoke receipt only within the runner-verified release route. */
export function browserReceiptUrlV1(home, route) {
  if (route !== undefined && route !== "") assert.match(route, /^\/🔌️plugin-modules\.[0-9a-f]{16}\/🏬️bim\/$/u, "Invalid verified BIM module route");
  return new URL((route || "/🔌️plugin-modules/🏬️bim/") + "🧾️receipt.json", home).href;
}
