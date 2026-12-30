import { createHash } from "node:crypto";

const digest = value => createHash("sha256").update(value).digest("hex");
const live = (control = {}) => !control.signal?.aborted && (control.deadline === undefined || control.clock.now() < control.deadline);
const clone = value => structuredClone(value);

/** 🗃️ Represents durable IDB metadata and separately persisted immutable candidate caches. */
export function durableStorage() {
  return { metadata: { sequence: 0, current: null, candidates: new Map(), releases: new Map(), pins: new Map() }, caches: new Map() };
}

/** 🧰️ Models one exclusive durable generation owner, not browser storage or a service worker. */
export function durableOwner(storage, { authorizeManifest = () => false, fault = () => {} } = {}) {
  const transaction = action => { const next = clone(storage.metadata); const result = action(next); storage.metadata = next; return result; };
  const complete = (release) => {
    const cache = storage.caches.get(release?.cache);
    return !!cache && release.manifest.assets.every(asset => { const bytes = cache.get(asset.url); return bytes instanceof Uint8Array && bytes.length === asset.length && digest(bytes) === asset.sha256; });
  };
  const ready = (meta, generation) => { const release = meta.releases.get(generation); return release && complete(release) ? release : null; };
  return {
    async begin(input) {
      const manifest = clone(input);
      if (!await authorizeManifest(clone(manifest)) || !manifest?.generation || !Array.isArray(manifest.assets) || !manifest.assets.length ||
          new Set(manifest.assets.map(a => a.url)).size !== manifest.assets.length || manifest.assets.some(a => typeof a.url !== "string" || !Number.isSafeInteger(a.length) || a.length < 0 || !/^[a-f0-9]{64}$/u.test(a.sha256))) throw new Error("unverified manifest");
      const token = transaction(meta => {
        if (meta.releases.has(manifest.generation) || [...meta.candidates.values()].some(candidate => candidate.manifest.generation === manifest.generation)) throw new Error("generation already owned");
        const token = "candidate-" + ++meta.sequence;
        meta.candidates.set(token, { manifest: clone(manifest), cache: token });
        return token;
      });
      storage.caches.set(token, new Map());
      return token;
    },
    async stage(token, asset, body, control = {}) {
      if (!live(control)) throw new Error("cancelled or deadline exceeded");
      const candidate = storage.metadata.candidates.get(token), expected = candidate?.manifest.assets.find(row => row.url === asset?.url);
      if (!expected || expected.length !== asset.length || expected.sha256 !== asset.sha256) throw new Error("foreign asset");
      const bytes = new Uint8Array(await new Response(body).arrayBuffer());
      if (!live(control)) throw new Error("cancelled or deadline exceeded");
      const sha256 = digest(bytes);
      if (bytes.length !== expected.length || sha256 !== expected.sha256) throw new Error("asset integrity mismatch");
      const cache = storage.caches.get(candidate.cache);
      if (!cache || !storage.metadata.candidates.has(token)) throw new Error("lease retired");
      cache.set(asset.url, bytes.slice());
      return { length: bytes.length, sha256 };
    },
    async commit(token, control = {}) {
      if (!live(control)) throw new Error("cancelled or deadline exceeded");
      transaction(meta => {
        const candidate = meta.candidates.get(token);
        if (!candidate || !complete(candidate)) throw new Error("incomplete candidate");
        if (!live(control)) throw new Error("cancelled or deadline exceeded");
        fault("before-publish");
        if (!live(control)) throw new Error("cancelled or deadline exceeded");
        const generation = candidate.manifest.generation;
        meta.releases.set(generation, candidate);
        meta.current = generation;
        meta.candidates.delete(token);
      });
      fault("after-publish");
    },
    async cancel(token) {
      const removed = transaction(meta => { if (!meta.candidates.has(token)) return false; meta.candidates.delete(token); return true; });
      if (removed) storage.caches.delete(token);
      return removed;
    },
    async pinNavigation({ clientId = "", resultingClientId = "", update = false, safe = false }) {
      return transaction(meta => {
        if (!resultingClientId || meta.pins.has(resultingClientId)) return null;
        const previous = clientId ? meta.pins.get(clientId) : null;
        if (clientId && !previous) return null;
        if (previous && update && !safe) return null;
        const generation = previous && !update ? previous : meta.current;
        if (!generation || !ready(meta, generation)) return null;
        meta.pins.set(resultingClientId, generation);
        return generation;
      });
    },
    async pinForClient(client) { return storage.metadata.pins.get(client) ?? null; },
    async readVerified(generation, path) {
      const release = ready(storage.metadata, generation), asset = release?.manifest.assets.find(row => row.url === path);
      if (!asset) return null;
      return new Response(storage.caches.get(release.cache).get(path).slice());
    },
    async readVerifiedHead(generation, path) {
      const release = ready(storage.metadata, generation), asset = release?.manifest.assets.find(row => row.url === path);
      if (!asset) return null;
      return new Response(null, { headers: { "content-length": String(asset.length), etag: '"' + asset.sha256 + '"' } });
    },
    async resolveCoreAsset(generation, request) { const release = ready(storage.metadata, generation); return release?.manifest.coreRoutes?.find(row => row.request === request)?.asset ?? null; },
    unavailable(reason) { return new Response(reason, { status: 503 }); },
    async close(client) { return transaction(meta => meta.pins.delete(client)); },
    async evict(generation) {
      const cache = transaction(meta => {
        if (meta.current === generation || [...meta.pins.values()].includes(generation)) return null;
        const release = meta.releases.get(generation); if (!release) return null;
        meta.releases.delete(generation); return release.cache;
      });
      if (!cache) return false;
      storage.caches.delete(cache); return true;
    },
    async recover() {
      const orphans = transaction(meta => { const names = [...meta.candidates.keys()]; meta.candidates.clear(); return names; });
      const liveCaches = new Set([...storage.metadata.releases.values(), ...storage.metadata.candidates.values()].map(entry => entry.cache));
      for (const token of storage.caches.keys()) if (token.startsWith("candidate-") && !liveCaches.has(token)) storage.caches.delete(token);
      return orphans.length;
    },
    state() { return clone(storage.metadata); },
  };
}
