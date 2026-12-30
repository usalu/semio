const hash = async value => [...new Uint8Array(await globalThis.crypto.subtle.digest("SHA-256", new TextEncoder().encode(JSON.stringify(value))))].map(byte => byte.toString(16).padStart(2, "0")).join("");
const digest = value => typeof value === "string" && /^[a-f0-9]{64}$/u.test(value);
const numeric = value => typeof value === "string" && /^[1-9][0-9]*$/u.test(value) && Number.isSafeInteger(Number(value));
const dir = "/" + ["🔌️plugin-modules", "📘️stdio-pdf"].map(encodeURIComponent).join("/") + "/";
export const versionPaths = Object.freeze(["🌉️bridge.js", "🧾️receipt.json", "🟨️.js", "semio_hub_stdio_pdf_1_7_editor_prototype_component.js"].map(name => dir + encodeURIComponent(name)).sort());
const versionSet = new Set(versionPaths);

/** 🧬️ Binds one declared numeric deployment ordinal and four exact assets to a verified inventory. */
export async function makeVersionEnvelope(inventory, token) {
  if (!numeric(token)) throw new Error("invalid deployment token");
  if (!inventory || inventory.schema !== "semio.pdf.offline-release-inventory/v1" || !digest(inventory.generation)) throw new Error("sealed inventory required");
  const { generation, ...content } = inventory;
  if (await hash(content) !== generation) throw new Error("inventory generation mismatch");
  const byPath = new Map((inventory.assets ?? []).map(asset => [asset.url, asset]));
  if (byPath.size !== inventory.assets.length || versionPaths.some(path => !byPath.has(path))) throw new Error("missing versioned asset");
  const routes = versionPaths.map(asset => {
    const row = byPath.get(asset);
    if (!digest(row.sha256) || !Number.isSafeInteger(row.length) || row.length < 0) throw new Error("invalid asset metadata");
    return { asset, request: asset + "?v=" + token, length: row.length, sha256: row.sha256 };
  });
  const payload = { schema: "semio.pdf.offline-version-routes/v1", inventoryGeneration: generation, token, routes };
  return { ...payload, generation: await hash(payload) };
}

/** 🧾️ Checks the sealed route record before using its exact generation and token. */
export async function validVersionEnvelope(record, pinnedGeneration) {
  if (!record || record.schema !== "semio.pdf.offline-version-routes/v1" || !digest(record.generation) ||
      !digest(pinnedGeneration) || record.inventoryGeneration !== pinnedGeneration || !numeric(record.token) ||
      !Array.isArray(record.routes) || record.routes.length !== versionPaths.length) return false;
  const { generation, ...payload } = record;
  if (await hash(payload) !== generation) return false;
  return record.routes.every((row, i) => row?.asset === versionPaths[i] && row.request === row.asset + "?v=" + record.token &&
    Number.isSafeInteger(row.length) && row.length >= 0 && digest(row.sha256));
}

/** 🏷️ Models immutable generation custody and monotonic deployment admission. */
export function createVersionRegistry() {
  const records = new Map();
  let current;
  return {
    async admit(verifiedInventory, token) {
      const record = await makeVersionEnvelope(verifiedInventory, token);
      const existing = records.get(record.inventoryGeneration);
      if (existing) {
        if (existing.generation !== record.generation) throw new Error("generation version already bound");
        return structuredClone(existing);
      }
      if (current && BigInt(record.token) <= BigInt(current.token)) throw new Error("deployment token must increase");
      const stored = structuredClone(record);
      records.set(stored.inventoryGeneration, stored);
      current = stored;
      return structuredClone(stored);
    },
    read(generation) { const found = records.get(generation); return found ? structuredClone(found) : undefined; },
    current() { return current ? structuredClone(current) : undefined; },
  };
}

/** 🧭️ Routes only four exact versioned assets; all other routes remain with the existing worker. */
export function withVersionRoutes({ origin, base, owner }) {
  if (new URL(origin).origin !== origin || !["http:", "https:"].includes(new URL(origin).protocol)) throw new Error("invalid origin");
  if (!base || typeof base.route !== "function" || !owner || typeof owner.pinForClient !== "function" ||
      typeof owner.readVersionEnvelope !== "function" || typeof owner.readVerified !== "function") throw new Error("missing generation owner");
  return {
    async route(request, context = {}) {
      let url;
      try { url = new URL(request.url); } catch { return null; }
      if (url.origin !== origin || !versionSet.has(url.pathname)) return base.route(request, context);
      const unavailable = () => new Response(null, { status: 503 });
      if (request.method !== "GET" || request.mode === "navigate" || request.url.includes("#") || !context.clientId) return unavailable();
      const pinned = await owner.pinForClient(context.clientId);
      if (!digest(pinned)) return unavailable();
      const record = await owner.readVersionEnvelope(pinned);
      if (!await validVersionEnvelope(record, pinned)) return unavailable();
      const row = record.routes.find(entry => entry.request === url.pathname + url.search);
      if (!row) return unavailable();
      return await owner.readVerified(pinned, row.asset) ?? unavailable();
    },
  };
}
