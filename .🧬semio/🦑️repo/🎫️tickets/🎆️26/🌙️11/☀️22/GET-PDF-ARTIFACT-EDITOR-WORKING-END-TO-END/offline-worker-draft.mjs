const DIGEST = /^[0-9a-f]{64}$/;
const EXACT_CORE_QUERY = /^\?h=[a-f0-9]{32}$/u;
const CORE_FILE = /\.core\d*\.wasm\.gz\.bin$/u;
const SEALED_INVENTORY = "semio.pdf.offline-release-inventory/v1";
const ROOTS = ["🧶️bundles", "🔌️plugin-modules", "renderer-modules", "🖼️assets"];
const EXTS = /\.(?:js|mjs|wasm|css|woff|woff2|ttf|otf|svg|bin|json|semio)$/i;
const USER = /^(?:documents?|drafts?|archives?|uploads?|user-data)$/i;
const TOP = new Set(["/", "/index.html", "/favicon.ico", "/favicon.svg", "/🔖️favicon.ico", "/🛡️favicon.svg"]);
const RESERVED = new Set(["/semio-release-worker.js", "/semio-release-manifest.json"]);

/** 🧭️ Exact static namespace; document and existing plugin-store routes remain outside it. */
export function staticPath(url) {
  if (typeof url !== "string" || !url.startsWith("/") || url.startsWith("//") || /[?#\\\u0000-\u001f]/u.test(url)) return false;
  if (url === "/") return true;
  try {
    const encoded = url.slice(1).split("/");
    const decoded = encoded.map(decodeURIComponent);
    if (decoded.some((p,i) => !p || p === "." || p === ".." || USER.test(p) || /[/\\\u0000-\u001f]/u.test(p) || encodeURIComponent(p) !== encoded[i])) return false;
    const path = "/" + decoded.join("/");
    if (RESERVED.has(path) || path.startsWith("/_semio/")) return false;
    return TOP.has(path) || (decoded.length > 1 && ROOTS.includes(decoded[0]) && EXTS.test(decoded.at(-1)) && !decoded.at(-1).endsWith(".d.ts"));
  } catch { return false; }
}
function alive(signal, clock, deadline) {
  if (signal?.aborted || clock.now() >= deadline) throw new Error("cancelled or deadline exceeded");
}
function validManifest(manifest) {
  if (!manifest || !DIGEST.test(manifest.generation) || !Array.isArray(manifest.assets) || !manifest.assets.length) return false;
  if (manifest.schema !== SEALED_INVENTORY && manifest.version !== 1) return false;
  let previous = "";
  for (const asset of manifest.assets) {
    if (!asset || !staticPath(asset.url) || asset.url <= previous || !Number.isSafeInteger(asset.length) || asset.length < 0 || !DIGEST.test(asset.sha256)) return false;
    previous = asset.url;
  }
  const a = manifest.assets.find(x => x.url === "/"), b = manifest.assets.find(x => x.url === "/index.html");
  return !!a && !!b && a.length === b.length && a.sha256 === b.sha256;
}

function admittedManifest(manifest) {
  if (!validManifest(manifest)) throw new Error("invalid manifest");
  const { generation } = manifest;
  const assets = manifest.assets.map(({ url, length, sha256 }) => ({ url, length, sha256 }));
  if (manifest.schema !== SEALED_INVENTORY) return { version: 1, generation, assets };
  const { schema, siteSha256, captureSha256, componentSha256, coreRoutes } = manifest;
  if (![siteSha256, captureSha256, componentSha256].every(value => typeof value === "string" && DIGEST.test(value)) ||
      !Array.isArray(coreRoutes) || !coreRoutes.length) throw new Error("invalid sealed inventory");
  const tag = componentSha256.slice(0, 32);
  const known = new Set(assets.map(({ url }) => url));
  let previous = "";
  const routes = coreRoutes.map(entry => {
    const { asset, request } = entry ?? {};
    if (!known.has(asset) || !CORE_FILE.test(asset) || asset <= previous || request !== asset + "?h=" + tag) {
      throw new Error("invalid sealed core route");
    }
    previous = asset;
    return { asset, request };
  });
  return { schema, siteSha256, captureSha256, componentSha256, assets, coreRoutes: routes, generation };
}
/** 🧱️ Build an existing-worker route; owner methods must provide persistent atomic custody. */
export function createOfflineRuntime({ origin, owner, fetchStatic, verifyManifest, clock }) {
  if (new URL(origin).origin !== origin || !["http:", "https:"].includes(new URL(origin).protocol)) throw Error("invalid origin");
  function claims(request) {
    const url = new URL(request.url);
    if (url.origin !== origin || !staticPath(url.pathname)) return false;
    if (request.method === "HEAD") return request.mode !== "navigate" && typeof owner.readVerifiedHead === "function";
    return request.method === "GET" && (request.mode !== "navigate" || url.pathname === "/" || url.pathname === "/index.html");
  }
  return {
    claims,
    async install(manifest, { signal, deadline, onProgress = () => {} }) {
      if (!Number.isFinite(deadline)) throw Error("invalid deadline");
      manifest = admittedManifest(manifest);
      if (manifest.schema === SEALED_INVENTORY && (typeof owner.resolveCoreAsset !== "function" ||
          typeof owner.readVerifiedHead !== "function")) {
        throw new Error("sealed static routes require a generation owner");
      }
      alive(signal, clock, deadline);
      if (!await verifyManifest(manifest)) throw new Error("manifest generation mismatch");
      alive(signal, clock, deadline);
      const token = await owner.begin(manifest);
      let committed = false;
      try {
        let count = 0;
        for (const asset of manifest.assets) {
          alive(signal, clock, deadline);
          const response = await fetchStatic(new Request(new URL(asset.url, origin), { method: "GET", credentials: "omit", redirect: "error", signal }));
          alive(signal, clock, deadline);
          if (!response.ok || response.redirected || (response.url && response.url !== new URL(asset.url, origin).href) || !response.body) throw new Error("invalid static response");
          const verified = await owner.stage(token, asset, response.body, { signal, deadline, clock });
          alive(signal, clock, deadline);
          if (verified.length !== asset.length || verified.sha256 !== asset.sha256) throw new Error("asset integrity mismatch");
          onProgress({ completed: ++count, total: manifest.assets.length });
        }
        alive(signal, clock, deadline);
        await owner.commit(token, { signal, deadline, clock }); committed = true;
      } finally { if (!committed) await owner.cancel(token); }
    },
    async route(request, { clientId = "", resultingClientId = "", update = false, safe = false } = {}) {
      const url = new URL(request.url);
      if (!claims(request)) return null;
      const unavailable = reason => request.method === "HEAD" ? new Response(null, { status: 503 }) : owner.unavailable(reason);
      if (url.hash || (url.search && (request.mode === "navigate" || !EXACT_CORE_QUERY.test(url.search) ||
          !CORE_FILE.test(url.pathname) || typeof owner.resolveCoreAsset !== "function"))) {
        return unavailable("unsupported-static-query");
      }
      const path = url.pathname;
      if (!url.search && CORE_FILE.test(path) && typeof owner.resolveCoreAsset === "function") {
        return unavailable("unsupported-static-query");
      }
      if (request.mode === "navigate") {
        if (path !== "/" && path !== "/index.html") return null;
        if (!resultingClientId) return owner.unavailable("navigation-identity");
        const generation = await owner.pinNavigation({ clientId, resultingClientId, update, safe });
        if (!generation) return owner.unavailable("release-unavailable");
        return await owner.readVerified(generation, path) ?? owner.unavailable("release-unavailable");
      }
      if (!clientId) return unavailable("client-identity");
      const generation = await owner.pinForClient(clientId);
      if (!generation) return unavailable("client-unpinned");
      if (url.search && await owner.resolveCoreAsset(generation, path + url.search) !== path) {
        return unavailable("unsupported-static-query");
      }
      if (request.method === "HEAD") {
        const response = await owner.readVerifiedHead(generation, path);
        if (!response?.ok || response.body !== null) return new Response(null, { status: 503 });
        return response;
      }
      return await owner.readVerified(generation, path) ?? owner.unavailable("asset-unavailable");
    }
  };
}
