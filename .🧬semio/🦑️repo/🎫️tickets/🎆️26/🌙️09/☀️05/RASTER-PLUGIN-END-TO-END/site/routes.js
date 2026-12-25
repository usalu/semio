/** 🛰️ The local routes of the static site, installed in the page and in every worker: documents and images live in IndexedDB, large program files are joined from compressed parts. No server and no service worker is involved. */
;(() => {
if (globalThis.__semioRoutes) return;
globalThis.__semioRoutes = true;
const SITE = /*SITE*/null;
const network = globalThis.fetch.bind(globalThis);
const DATABASE = "semio-static-store";
const PARTS_CACHE = "semio-parts";
const LIMIT = 256 * 1024 * 1024;
const STORES = ["documents", "owners", "blobs", "meta"];

/** 🗄️ Opens the one database of the local routes. */
const open = () => new Promise((resolve, reject) => {
  const request = indexedDB.open(DATABASE, 2);
  request.onupgradeneeded = () => { for (const name of STORES) if (!request.result.objectStoreNames.contains(name)) request.result.createObjectStore(name); };
  request.onsuccess = () => resolve(request.result);
  request.onerror = () => reject(request.error);
});

/** 🧾️ Runs one transaction and resolves with the body's answer once it is durable; a thrown refusal aborts it. */
async function transact(mode, body) {
  const database = await open();
  try {
    return await new Promise((resolve, reject) => {
      const transaction = database.transaction(STORES, mode, { durability: "strict" });
      let answer;
      transaction.oncomplete = () => resolve(answer);
      transaction.onerror = transaction.onabort = () => reject(transaction.error ?? answer);
      const store = (name) => transaction.objectStore(name);
      const get = (name, key) => new Promise((ready) => { store(name).get(key).onsuccess = (event) => ready(event.target.result); });
      const keys = (name) => new Promise((ready) => { store(name).getAllKeys().onsuccess = (event) => ready(event.target.result); });
      body({ get, keys, put: (name, key, value) => store(name).put(value, key), drop: (name, key) => store(name).delete(key), refuse: (status) => { answer = { status }; transaction.abort(); } }).then((value) => { if (value !== undefined) answer = value; });
    });
  } finally { database.close(); }
}

const empty = (status) => new Response(null, { status, headers: { "cache-control": "no-store" } });
const bytes = (body, type) => new Response(body, { status: 200, headers: { "content-type": type, "cache-control": "no-store" } });
const json = (status, body) => new Response(`${JSON.stringify(body)}\n`, { status, headers: { "content-type": "application/json", "cache-control": "no-store" } });
const hex = (buffer) => Array.from(new Uint8Array(buffer), (byte) => byte.toString(16).padStart(2, "0")).join("");

const digest = async (body) => hex(await crypto.subtle.digest("SHA-256", body));
const copyKey = (key, sha256) => `${key}\n${sha256}`;
const held = (meta) => new Set([meta.newest, meta.previous, meta.opened, meta.attempting, ...(meta.aside ?? []).map((row) => row.sha256)].filter(Boolean));

/** 🧹️ Writes the record of one document and drops the bytes it no longer names. */
function settle({ put, drop }, key, before, after) {
  put("meta", key, after);
  const kept = held(after);
  for (const sha256 of held(before)) if (!kept.has(sha256)) drop("documents", copyKey(key, sha256));
}

/** 🕰️ A copy saved now, by the device clock: the newest, with the one before it unless the store is too full for both. The first save fixes when the document was created. */
function keep(store, key, meta, sha256, body, full) {
  const now = Date.now();
  const after = { ...meta, createdAt: meta.createdAt ?? now, savedAt: now, newest: sha256, previous: full ? undefined : sha256 === meta.newest ? meta.previous : meta.newest, aside: (meta.aside ?? []).filter((row) => row.sha256 !== sha256) };
  store.put("documents", copyKey(key, sha256), body);
  settle(store, key, meta, after);
}

/** 🚧️ Takes a copy that failed to open out of the rotation and keeps its bytes for download. */
async function setAside(store, key, meta, sha256) {
  const bytes = (await store.get("documents", copyKey(key, sha256)))?.byteLength ?? 0;
  const [newest, previous] = [...new Set([meta.newest, meta.previous, meta.opened])].filter((other) => other && other !== sha256);
  const after = { ...meta, newest, previous, opened: meta.opened === sha256 ? undefined : meta.opened, attempting: undefined, aside: [...(meta.aside ?? []).filter((row) => row.sha256 !== sha256), { sha256, bytes, at: Date.now() }] };
  settle(store, key, meta, after);
}

/** 🚦️ `POST /semio-backbone/start`, once per page start: a load still marked as attempted did not finish, so its copy is set aside. */
const start = () => transact("readwrite", async (store) => {
  let count = 0;
  for (const key of await store.keys("meta")) {
    const meta = await store.get("meta", key);
    if (meta.attempting) { await setAside(store, key, meta, meta.attempting); count++; }
  }
  return { setAside: count };
});

/** 💾️ `/semio-backbone`: the kept copies of one document (the newest, the one before, the last that opened, and those set aside), and the reserve, stage, publish and retire steps of its first copy. */
async function backbone(request, url) {
  if (url.pathname === "/semio-backbone/start") return request.method === "POST" ? json(200, await start()) : empty(405);
  const uri = url.searchParams.get("uri");
  if (!uri) return empty(400);
  const key = `${uri}\n${url.searchParams.get("documentId") ?? "studio"}`;
  const route = url.pathname.slice("/semio-backbone/".length);
  const action = url.pathname.startsWith("/semio-backbone/canonical-bootstrap/") ? url.pathname.slice("/semio-backbone/canonical-bootstrap/".length) : null;
  if (url.pathname === "/semio-backbone" && request.method === "GET") {
    const attempt = url.searchParams.get("attempt") === "1";
    const found = await transact(attempt ? "readwrite" : "readonly", async (store) => {
      const owner = await store.get("owners", key);
      if (owner && owner.state !== "generic" && owner.state !== "retired") return { body: owner.state === "published" ? owner.archive : undefined };
      const meta = (await store.get("meta", key)) ?? {};
      if (attempt && meta.newest) settle(store, key, meta, { ...meta, attempting: meta.newest });
      return { sha256: meta.newest, aside: meta.aside?.length ?? 0, body: meta.newest ? await store.get("documents", copyKey(key, meta.newest)) : undefined };
    });
    const response = found.body ? bytes(found.body, "application/octet-stream") : empty(204);
    if (found.sha256) response.headers.set("x-semio-copy", found.sha256);
    response.headers.set("x-semio-set-aside", String(found.aside ?? 0));
    return response;
  }
  if ((route === "opened" || route === "failed" || route === "cancelled") && request.method === "POST") {
    await transact("readwrite", async (store) => {
      const meta = await store.get("meta", key);
      if (!meta?.attempting) return;
      if (route === "failed") await setAside(store, key, meta, meta.attempting);
      else settle(store, key, meta, { ...meta, opened: route === "opened" ? meta.attempting : meta.opened, attempting: undefined });
    });
    return empty(204);
  }
  if ((route === "aside" || route.startsWith("aside/")) && request.method === "GET") {
    const sha256 = route.slice("aside/".length);
    const found = await transact("readonly", async ({ get }) => {
      const rows = (await get("meta", key))?.aside ?? [];
      return { rows, body: rows.some((row) => row.sha256 === sha256) ? await get("documents", copyKey(key, sha256)) : undefined };
    });
    if (route === "aside") return json(200, found.rows);
    return found.body ? bytes(found.body, "application/octet-stream") : empty(404);
  }
  const body = await request.arrayBuffer();
  if (body.byteLength > LIMIT) return empty(413);
  if (url.pathname === "/semio-backbone" && request.method === "PUT") {
    const sha256 = await digest(body);
    const save = (full) => transact("readwrite", async (store) => {
      const { get, put, refuse } = store;
      const owner = await get("owners", key);
      if (owner?.state === "reserved" || owner?.state === "published") return refuse(409);
      if (owner?.state === "retired") put("owners", key, { epoch: owner.epoch, state: "generic" });
      keep(store, key, (await get("meta", key)) ?? {}, sha256, body, full);
      return { status: 200 };
    }).catch((error) => (error?.status ? error : Promise.reject(error)));
    const done = await save(false).catch((error) => (error?.name === "QuotaExceededError" ? save(true) : Promise.reject(error)));
    return done.status === 200 ? bytes(new Uint8Array(), "application/octet-stream") : empty(done.status);
  }
  if (action === "reserve" && request.method === "POST") {
    const reserve = JSON.parse(new TextDecoder().decode(body));
    const capability = hex(crypto.getRandomValues(new Uint8Array(32)));
    const epoch = await transact("readwrite", async (store) => {
      const { get, put } = store;
      const next = ((await get("owners", key))?.epoch ?? 0) + 1;
      put("owners", key, { epoch: next, capability, state: "reserved", aggregate: reserve.aggregateSha256 });
      return next;
    });
    return json(201, { schema: "semio.backbone.canonical-bootstrap-folder-mirror-owner/v1", epoch, capability });
  }
  const epoch = Number(request.headers.get("x-semio-canonical-bootstrap-epoch"));
  const capability = (request.headers.get("authorization") ?? "").replace(/^SemioFolderBootstrap /u, "");
  const steps = { stage: "PUT", publish: "POST", retire: "POST" };
  if (steps[action] !== request.method) return empty(405);
  const done = await transact("readwrite", async (store) => {
    const { get, put, refuse } = store;
    const owner = await get("owners", key);
    const current = owner && owner.epoch === epoch && owner.capability === capability;
    if (!current || (action === "retire" ? !["reserved", "published"].includes(owner.state) : owner.state !== "reserved")) return refuse(409);
    if (action === "publish" && !owner.archive) return refuse(409);
    if (action === "stage") put("owners", key, { ...owner, archive: body });
    if (action === "publish") { put("owners", key, { ...owner, state: "published" }); const now = Date.now(); const meta = (await get("meta", key)) ?? {}; put("meta", key, { ...meta, createdAt: meta.createdAt ?? now, savedAt: now }); }
    if (action === "retire") put("owners", key, { epoch, capability, state: "retired" });
    return { status: 204 };
  }).catch((error) => (error?.status ? error : Promise.reject(error)));
  return empty(done.status);
}

/** 🫧️ `/semio-blob`: the content-addressed image store; the writer names the digest of the bytes it sends. */
async function blob(request, url) {
  if (request.method === "PUT") {
    const hash = url.searchParams.get("hash");
    if (!hash) return json(422, { code: "blob.hash-mismatch" });
    const body = await request.arrayBuffer();
    const type = url.searchParams.get("mediaType") ?? "application/octet-stream";
    await transact("readwrite", async ({ get, put }) => { if (!(await get("blobs", hash))) put("blobs", hash, { type, body }); });
    return json(200, { hash });
  }
  if (request.method !== "GET") return empty(405);
  const hash = url.pathname.slice("/semio-blob/".length);
  if (!hash) return empty(400);
  const row = await transact("readonly", async ({ get }) => ({ row: await get("blobs", hash) }));
  return row.row ? bytes(row.row.body, row.row.type) : empty(404);
}

/** 📦️ One part of a split file, from the cache or else the network; part names carry their content digest, so a cached part never goes stale. */
async function part(path) {
  const cache = await caches.open(PARTS_CACHE).catch(() => null);
  const held = await cache?.match(path).catch(() => undefined);
  if (held) return held;
  const response = await network(path);
  if (!response.ok) throw new TypeError(`part ${path} answered ${response.status}`);
  await cache?.put(path, response.clone()).catch(() => undefined);
  return response;
}

/** 🧵️ The original file as one stream: its compressed parts in order through the browser's gzip decoder. */
function joined(file) {
  let index = 0;
  let reader = null;
  const parts = new ReadableStream({
    async pull(controller) {
      for (;;) {
        if (reader === null) {
          if (index === file.parts.length) return controller.close();
          reader = (await part(file.parts[index++].path)).body.getReader();
        }
        const { done, value } = await reader.read();
        if (!done) return controller.enqueue(value);
        reader = null;
      }
    },
    cancel: (reason) => reader?.cancel(reason),
  });
  return new Response(parts.pipeThrough(new DecompressionStream("gzip")), { headers: { "content-type": file.type } });
}

/** 🚨️ Turns a failed local route into the answer the shell understands; a full browser store is its own status. */
const failed = (error) => (error?.name === "QuotaExceededError" ? json(507, { code: "storage.full" }) : new Response(String(error), { status: 500 }));

/** 🧭️ The local answer for one address of this origin, or `null` when the request goes to the network. */
function local(url) {
  if (url.origin !== location.origin) return null;
  if (url.pathname === "/semio-backbone" || url.pathname.startsWith("/semio-backbone/")) return (request) => backbone(request, url).catch(failed);
  if (url.pathname === "/semio-blob" || url.pathname.startsWith("/semio-blob/")) return (request) => blob(request, url).catch(failed);
  const file = SITE.files.find((row) => decodeURIComponent(row.path) === decodeURIComponent(url.pathname));
  return file ? () => Promise.resolve(joined(file)) : null;
}

globalThis.fetch = (input, init) => {
  const address = input instanceof Request ? input.url : String(input);
  const answer = local(new URL(address, location.href));
  return answer ? answer(new Request(input instanceof Request ? input : new URL(address, location.href), init)) : network(input, init);
};
})();
