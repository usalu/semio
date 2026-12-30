import { staticPath } from "./offline-worker-draft.mjs";
import { makeVersionEnvelope } from "./offline-version-routes.mjs";

const digest = value => typeof value === "string" && /^[a-f0-9]{64}$/u.test(value);
const token = value => typeof value === "string" && /^[1-9][0-9]*$/u.test(value) && Number.isSafeInteger(Number(value));
const sha = async bytes => [...new Uint8Array(await globalThis.crypto.subtle.digest("SHA-256", bytes))].map(byte => byte.toString(16).padStart(2, "0")).join("");
const bytes = value => new TextEncoder().encode(value);
const headKeys = ["schema", "origin", "inventorySha256", "generation", "siteSha256", "captureSha256", "componentSha256", "token", "versionEnvelopeGeneration"].sort();
const inventoryKeys = ["schema", "siteSha256", "captureSha256", "componentSha256", "assets", "coreRoutes", "generation"].sort();
const keysAre = (value, wanted) => value && typeof value === "object" && !Array.isArray(value) && JSON.stringify(Object.keys(value).sort()) === JSON.stringify(wanted);

/** 🛡️ Binds candidate bytes to a publisher-authorized tuple already supplied by trusted deployment bootstrap. */
export async function prepareReleaseAuthority({ trustedBootstrapTuple, origin, inventoryBytes, maximumBytes = 2_000_000 }) {
  const head = structuredClone(trustedBootstrapTuple), candidate = inventoryBytes instanceof Uint8Array ? inventoryBytes.slice() : null;
  if (!keysAre(head, headKeys) || head.schema !== "semio.pdf.static-release-trust/v1" || !token(head.token) ||
      ![head.inventorySha256, head.generation, head.siteSha256, head.captureSha256, head.componentSha256, head.versionEnvelopeGeneration].every(digest)) throw new Error("invalid bootstrap trust tuple");
  let parsedOrigin;
  try { parsedOrigin = new URL(origin); } catch { throw new Error("invalid deployment origin"); }
  if (parsedOrigin.origin !== origin || parsedOrigin.protocol !== "https:" || head.origin !== origin) throw new Error("deployment origin mismatch");
  if (!Number.isSafeInteger(maximumBytes) || maximumBytes < 1 || maximumBytes > 2_000_000 || !candidate || candidate.length === 0 || candidate.length > maximumBytes) throw new Error("inventory bytes unavailable or too large");
  if (await sha(candidate) !== head.inventorySha256) throw new Error("authorized inventory digest mismatch");
  let text, inventory;
  try { text = new TextDecoder("utf-8", { fatal: true }).decode(candidate); inventory = JSON.parse(text); } catch { throw new Error("invalid inventory encoding"); }
  if (!keysAre(inventory, inventoryKeys) || JSON.stringify(inventory) !== text || inventory.schema !== "semio.pdf.offline-release-inventory/v1" ||
      inventory.generation !== head.generation || inventory.siteSha256 !== head.siteSha256 || inventory.captureSha256 !== head.captureSha256 || inventory.componentSha256 !== head.componentSha256) throw new Error("authorized inventory identity mismatch");
  if (!Array.isArray(inventory.assets) || !inventory.assets.length || !Array.isArray(inventory.coreRoutes) || !inventory.coreRoutes.length) throw new Error("invalid inventory closure");
  let previous = "";
  for (const asset of inventory.assets) {
    if (!keysAre(asset, ["length", "sha256", "url"]) || !staticPath(asset.url) || asset.url <= previous || !Number.isSafeInteger(asset.length) || asset.length < 0 || !digest(asset.sha256)) throw new Error("invalid inventory asset");
    previous = asset.url;
  }
  const assets = new Map(inventory.assets.map(asset => [asset.url, asset]));
  const root = assets.get("/"), index = assets.get("/index.html");
  if (!root || !index || root.sha256 !== index.sha256 || root.length !== index.length) throw new Error("invalid inventory root");
  previous = "";
  for (const route of inventory.coreRoutes) {
    if (!keysAre(route, ["asset", "request"]) || !assets.has(route.asset) || !/\.core\d*\.wasm\.gz\.bin$/u.test(route.asset) || route.asset <= previous || route.request !== route.asset + "?h=" + inventory.componentSha256.slice(0,32)) throw new Error("invalid inventory core route");
    previous = route.asset;
  }
  const envelope = await makeVersionEnvelope(inventory, head.token);
  if (envelope.generation !== head.versionEnvelopeGeneration) throw new Error("authorized version envelope mismatch");
  const canonicalInventory = JSON.stringify(inventory), canonicalEnvelope = JSON.stringify(envelope);
  const matches = value => { try { return JSON.stringify(value) === canonicalInventory; } catch { return false; } };
  return Object.freeze({
    generation: head.generation,
    token: head.token,
    inventory: structuredClone(inventory),
    envelope: structuredClone(envelope),
    verifyManifest: async value => matches(value),
    authorizeManifest: async value => matches(value),
    versionForManifest: async value => { if (!matches(value)) throw new Error("unauthorized inventory"); return structuredClone(envelope); },
    authorizeVersionEnvelope: async (value, record) => matches(value) && JSON.stringify(record) === canonicalEnvelope,
  });
}
