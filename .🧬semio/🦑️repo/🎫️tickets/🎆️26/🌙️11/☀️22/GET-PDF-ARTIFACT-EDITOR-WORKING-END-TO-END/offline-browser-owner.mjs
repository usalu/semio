const initial = () => ({ sequence: 0, current: null, recovering: null, candidates: new Map(), releases: new Map(), pins: new Map() });
const copy = value => structuredClone(value);
const alive = control => !control?.signal?.aborted && (control?.deadline === undefined || control.clock.now() < control.deadline);
const check = control => { if (!alive(control)) throw new Error("cancelled or deadline exceeded"); };
const hex = data => [...new Uint8Array(data)].map(byte => byte.toString(16).padStart(2, "0")).join("");

/** 🗃️ Creates a dedicated browser-IDB and CacheStorage owner; authorization and client identity stay external. */
export async function createBrowserOfflineOwner({ indexedDB, caches, locks, crypto, origin, databaseName, cachePrefix, authorizeManifest, authorizeRecovery, mimeTypeForPath, maxAssetBytes, versionForManifest = async () => null, authorizeVersionEnvelope = async () => false }) {
  if (!indexedDB || !caches || !locks?.request || !crypto?.subtle || !databaseName || !cachePrefix ||
      typeof authorizeManifest !== "function" || typeof authorizeRecovery !== "function" || typeof mimeTypeForPath !== "function" || !Number.isSafeInteger(maxAssetBytes) || maxAssetBytes < 1 ||
      new URL(origin).origin !== origin || !["http:", "https:"].includes(new URL(origin).protocol)) throw new Error("invalid offline owner dependencies");
  const request = indexedDB.open(databaseName, 1);
  const db = await new Promise((resolve, reject) => {
    request.onupgradeneeded = () => { if (!request.result.objectStoreNames.contains("owner")) request.result.createObjectStore("owner"); };
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
    request.onblocked = () => reject(new Error("offline owner database blocked"));
  });
  db.onversionchange = () => db.close();
  const lockName = databaseName + ":static-release-owner";
  const locked = (action, signal) => locks.request(lockName, { mode: "exclusive", ...(signal ? { signal } : {}) }, action);
  const tx = (write, action, control) => new Promise((resolve, reject) => {
    try { check(control); } catch (error) { reject(error); return; }
    const transaction = db.transaction("owner", write ? "readwrite" : "readonly"), store = transaction.objectStore("owner");
    let answer, failure, timer;
    const stop = () => { try { transaction.abort(); } catch {} };
    if (control?.signal) control.signal.addEventListener("abort", stop, { once: true });
    if (control?.deadline !== undefined) timer = setTimeout(stop, Math.max(0, Math.min(2147483647, control.deadline - control.clock.now())));
    const cleanup = () => { if (timer !== undefined) clearTimeout(timer); control?.signal?.removeEventListener("abort", stop); };
    transaction.oncomplete = () => { cleanup(); resolve(answer); };
    transaction.onabort = transaction.onerror = () => { cleanup(); reject(failure ?? transaction.error ?? new Error("offline metadata transaction aborted")); };
    const get = store.get("state");
    get.onsuccess = () => {
      try {
        check(control);
        const state = get.result ?? initial();
        answer = action(state);
        check(control);
        if (write) store.put(state, "state");
      } catch (error) { failure = error; stop(); }
    };
    get.onerror = () => { failure = get.error; stop(); };
  });
  const mutate = (action, control) => locked(() => tx(true, action, control), control?.signal);
  const inspect = action => tx(false, action);
  const readAll = async (body, expected, control) => {
    check(control);
    if (!body) throw new Error("missing body");
    const reader = body.getReader(), chunks = []; let length = 0, timer;
    const interrupt = () => { void reader.cancel("cancelled or deadline exceeded").catch(() => undefined); };
    control?.signal?.addEventListener("abort", interrupt, { once: true });
    if (control?.deadline !== undefined) timer = setTimeout(interrupt, Math.max(0, Math.min(2147483647, control.deadline - control.clock.now())));
    try {
      for (;;) {
        check(control);
        const value = await reader.read();
        check(control);
        if (value.done) break;
        if (!(value.value instanceof Uint8Array)) throw new Error("invalid byte stream");
        length += value.value.byteLength;
        if (length > expected || length > maxAssetBytes) throw new Error("asset exceeds declared size");
        chunks.push(value.value.slice());
      }
    } catch (error) { void reader.cancel(error).catch(() => undefined); throw error; }
    finally { if (timer !== undefined) clearTimeout(timer); control?.signal?.removeEventListener("abort", interrupt); reader.releaseLock(); }
    if (length !== expected) throw new Error("asset length mismatch");
    const bytes = new Uint8Array(length); let at = 0;
    for (const chunk of chunks) { bytes.set(chunk, at); at += chunk.length; }
    const sha256 = hex(await crypto.subtle.digest("SHA-256", bytes));
    check(control);
    return { bytes, sha256 };
  };
  const checkVersion = (state, envelope) => {
    const current = state.releases.get(state.current)?.versionEnvelope;
    if (!current) return;
    if (!envelope || BigInt(envelope.token) <= BigInt(current.token)) throw new Error("release version replay");
  };
  const key = path => new URL(path, origin).href;
  const verified = async (release, path, control, full = false) => {
    if (!release || !release.manifest.assets.some(asset => asset.url === path)) return null;
    const names = await caches.keys();
    if (!names.includes(release.cache)) return null;
    const cache = await caches.open(release.cache); let selected = null;
    for (const asset of release.manifest.assets) {
      check(control);
      const response = await cache.match(key(asset.url));
      if (!response || !response.ok || response.headers.get("x-semio-generation") !== release.manifest.generation ||
          response.headers.get("x-semio-sha256") !== asset.sha256 || response.headers.get("x-semio-length") !== String(asset.length)) return null;
      if (!full && asset.url !== path) continue;
      try {
        const checked = await readAll(response.body, asset.length, control);
        if (checked.sha256 !== asset.sha256) return null;
        if (asset.url === path) selected = { bytes: checked.bytes };
      } catch (error) { if (!alive(control)) throw error; return null; }
    }
    return selected;
  };
  return {
    async begin(input) {
      const manifest = copy(input);
      if (!await authorizeManifest(copy(manifest)) || !manifest?.generation || !Array.isArray(manifest.assets) || !manifest.assets.length ||
          new Set(manifest.assets.map(a => a.url)).size !== manifest.assets.length || manifest.assets.some(a => typeof a.url !== "string" || !a.url.startsWith("/") || a.url.startsWith("//") || /[?#]/u.test(a.url) || !Number.isSafeInteger(a.length) || a.length < 0 || a.length > maxAssetBytes || !/^[a-f0-9]{64}$/u.test(a.sha256))) throw new Error("unverified manifest");
      const envelope = copy(await versionForManifest(copy(manifest)));
      if (envelope !== null) {
        const record = copy(envelope), assets = new Map(manifest.assets.map(asset => [asset.url, asset]));
        if (record.inventoryGeneration !== manifest.generation || typeof record.token !== "string" || !/^[1-9][0-9]*$/u.test(record.token) || !Number.isSafeInteger(Number(record.token)) || !Array.isArray(record.routes) || record.routes.length !== 4 ||
            new Set(record.routes.map(route => route.asset)).size !== 4 || record.routes.some(route => {
              const asset = assets.get(route.asset);
              return !asset || asset.length !== route.length || asset.sha256 !== route.sha256;
            }) || !await authorizeVersionEnvelope(copy(manifest), copy(record))) throw new Error("unverified version envelope");
      }
      return mutate(state => {
        if (state.recovering) throw new Error("offline recovery in progress");
        checkVersion(state, envelope);
        if (state.releases.has(manifest.generation) || [...state.candidates.values()].some(entry => entry.manifest.generation === manifest.generation)) throw new Error("generation already owned");
        if (!Number.isSafeInteger(state.sequence + 1)) throw new Error("candidate sequence exhausted");
        const token = "candidate-" + ++state.sequence;
        state.candidates.set(token, { manifest, versionEnvelope: copy(envelope), cache: cachePrefix + token, status: "staging", members: new Map() });
        return token;
      });
    },
    async stage(token, asset, body, control = {}) {
      await mutate(state => {
        check(control);
        const entry = state.candidates.get(token), expected = entry?.manifest.assets.find(row => row.url === asset?.url);
        if (!expected || entry.status !== "staging" || expected.length !== asset.length || expected.sha256 !== asset.sha256 || entry.members.has(asset.url)) throw new Error("foreign or already staged asset");
        entry.members.set(asset.url, "writing");
      }, control);
      try {
        const data = await readAll(body, asset.length, control);
        if (data.sha256 !== asset.sha256) throw new Error("asset integrity mismatch");
        const candidate = await inspect(state => state.candidates.get(token));
        if (!candidate) throw new Error("lease retired");
        const cache = await caches.open(candidate.cache);
        await cache.put(key(asset.url), new Response(data.bytes, { headers: { "x-semio-generation": candidate.manifest.generation, "x-semio-sha256": asset.sha256, "x-semio-length": String(asset.length) } }));
        check(control);
        const reread = await cache.match(key(asset.url));
        if (!reread) throw new Error("cache write missing");
        const checked = await readAll(reread.body, asset.length, control);
        if (checked.sha256 !== asset.sha256) throw new Error("cache write corrupted");
        await mutate(state => { const entry = state.candidates.get(token); if (!entry || entry.status !== "staging" || entry.members.get(asset.url) !== "writing") throw new Error("lease retired"); entry.members.set(asset.url, "ready"); }, control);
        return { length: data.bytes.length, sha256: data.sha256 };
      } catch (error) {
        await mutate(state => { const entry = state.candidates.get(token); if (entry?.status === "staging" && entry.members.get(asset.url) === "writing") entry.members.delete(asset.url); }).catch(() => undefined);
        throw error;
      }
    },
    async commit(token, control = {}) {
      const entry = await mutate(state => {
        check(control); const candidate = state.candidates.get(token);
        if (!candidate || candidate.status !== "staging" || candidate.manifest.assets.some(asset => candidate.members.get(asset.url) !== "ready")) throw new Error("incomplete candidate");
        candidate.status = "verifying"; return copy(candidate);
      }, control);
      try {
        if (!await verified(entry, entry.manifest.assets[0].url, control, true)) throw new Error("incomplete candidate");
        await mutate(state => {
          check(control); const candidate = state.candidates.get(token);
          if (!candidate || candidate.status !== "verifying") throw new Error("lease retired");
          checkVersion(state, candidate.versionEnvelope);
          state.releases.set(candidate.manifest.generation, candidate);
          state.current = candidate.manifest.generation;
          state.candidates.delete(token);
        }, control);
      } catch (error) {
        await mutate(state => { const candidate = state.candidates.get(token); if (candidate?.status === "verifying") candidate.status = "staging"; }).catch(() => undefined);
        throw error;
      }
    },
    async cancel(token) {
      const cache = await mutate(state => { const candidate = state.candidates.get(token); if (!candidate) return null; state.candidates.delete(token); return candidate.cache; });
      if (!cache) return false;
      await caches.delete(cache); return true;
    },
    async pinNavigation({ clientId = "", resultingClientId = "", update = false, safe = false }) {
      const selection = await inspect(state => {
        if (!resultingClientId || state.pins.has(resultingClientId)) return null;
        const prior = clientId ? state.pins.get(clientId) : null;
        if (clientId && !prior || prior && update && !safe) return null;
        const generation = prior && !update ? prior : state.current;
        const release = state.releases.get(generation);
        return release ? { generation, release: copy(release), prior } : null;
      });
      if (!selection || !await verified(selection.release, selection.release.manifest.assets[0].url)) return null;
      return mutate(state => {
        if (state.pins.has(resultingClientId) || !state.releases.has(selection.generation) ||
            (clientId && state.pins.get(clientId) !== selection.prior) ||
            ((!selection.prior || update) && state.current !== selection.generation)) return null;
        state.pins.set(resultingClientId, selection.generation); return selection.generation;
      });
    },
    async pinForClient(client) { return inspect(state => state.pins.get(client) ?? null); },
    async readVersionEnvelope(generation) { return inspect(state => copy(state.releases.get(generation)?.versionEnvelope ?? null)); },
    async readVerified(generation, path) {
      const release = await inspect(state => state.releases.get(generation));
      const found = await verified(release, path);
      if (!found) return null;
      const mime = mimeTypeForPath(path);
      if (typeof mime !== "string" || !/^[a-z0-9.+-]+\/[a-z0-9.+-]+$/iu.test(mime)) return null;
      return new Response(found.bytes, { headers: { "content-type": mime } });
    },
    async readVerifiedHead(generation, path) {
      const release = await inspect(state => state.releases.get(generation));
      const found = await verified(release, path);
      if (!found) return null;
      const asset = release.manifest.assets.find(row => row.url === path), mime = mimeTypeForPath(path);
      if (typeof mime !== "string" || !/^[a-z0-9.+-]+\/[a-z0-9.+-]+$/iu.test(mime)) return null;
      const headers = new Headers({ "content-type": mime });
      headers.set("content-length", String(asset.length)); headers.set("etag", '"' + asset.sha256 + '"');
      return new Response(null, { headers });
    },
    async resolveCoreAsset(generation, exact) { return inspect(state => state.releases.get(generation)?.manifest.coreRoutes?.find(row => row.request === exact)?.asset ?? null); },
    unavailable(reason) { return new Response(reason, { status: 503, headers: { "cache-control": "no-store" } }); },
    async close(client) { return mutate(state => state.pins.delete(client)); },
    async evict(generation) {
      const cache = await mutate(state => {
        if (state.current === generation || [...state.pins.values()].includes(generation)) return null;
        const entry = state.releases.get(generation); if (!entry) return null;
        state.releases.delete(generation); return entry.cache;
      });
      if (!cache) return false;
      await caches.delete(cache); return true;
    },
    async recover(proof) {
      const marker = await mutate(state => {
        if (!Number.isSafeInteger(state.sequence + 1)) throw new Error("candidate sequence exhausted");
        state.recovering = "recovery-" + ++state.sequence; return state.recovering;
      });
      try {
        if (!await authorizeRecovery(proof)) throw new Error("recovery authority required");
        const pending = await mutate(state => {
          if (state.recovering !== marker) throw new Error("recovery superseded");
          const count = state.candidates.size; state.candidates.clear(); return count;
        });
        for (const cache of await caches.keys()) {
          if (!cache.startsWith(cachePrefix + "candidate-")) continue;
          const live = await inspect(state => [...state.releases.values(), ...state.candidates.values()].some(item => item.cache === cache));
          if (!live) await caches.delete(cache);
        }
        return pending;
      } finally {
        await mutate(state => { if (state.recovering === marker) state.recovering = null; });
      }
    },
    async closeDatabase() { db.close(); },
  };
}
