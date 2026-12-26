/** 🛰️ The local routes of the static site, installed in the page and in every worker: documents and images live in IndexedDB, large program files are joined from compressed parts. No server and no service worker is involved. */
;(() => {
if (globalThis.__semioRoutes) return;
globalThis.__semioRoutes = true;
const SITE = /*SITE*/null;
const network = globalThis.fetch.bind(globalThis);
const DATABASE = "semio-static-store";
const PARTS_CACHE = "semio-parts";
const LIMIT = 256 * 1024 * 1024;
const CHANGES = "semio-static-changes";
const writer = (globalThis.__semioStoreWriter = crypto.randomUUID());

/** 📣️ Tells the other tabs which folder was just saved, so they show it instead of overwriting it. */
function announce(uri) {
  const channel = new BroadcastChannel(CHANGES);
  channel.postMessage({ uri, writer });
  channel.close();
}

/** 🗄️ Opens the one database of the local routes. */
const open = () => new Promise((resolve, reject) => {
  const request = indexedDB.open(DATABASE, 1);
  request.onupgradeneeded = () => { for (const name of ["documents", "owners", "blobs"]) request.result.createObjectStore(name); };
  request.onsuccess = () => resolve(request.result);
  request.onerror = () => reject(request.error);
});

/** 🧾️ Runs one transaction and resolves with the body's answer once it is durable; a thrown refusal aborts it. */
async function transact(mode, body) {
  const database = await open();
  try {
    return await new Promise((resolve, reject) => {
      const transaction = database.transaction(["documents", "owners", "blobs"], mode, { durability: "strict" });
      let answer, complete = false, finished = false;
      const finish = () => { if (complete && finished) resolve(answer); };
      transaction.oncomplete = () => { complete = true; finish(); };
      transaction.onabort = () => reject(transaction.error ?? answer ?? new Error("IndexedDB transaction aborted"));
      const store = (name) => transaction.objectStore(name);
      const get = (name, key) => new Promise((ready, fail) => {
        const request = store(name).get(key);
        request.onsuccess = () => ready(request.result);
        request.onerror = () => fail(request.error ?? new Error("IndexedDB read failed"));
      });
      Promise.resolve().then(() => body({ get, put: (name, key, value) => store(name).put(value, key), refuse: (status) => { answer = { status }; transaction.abort(); } })).then((value) => {
        if (value !== undefined) answer = value;
        finished = true;
        finish();
      }, (error) => {
        try { transaction.abort(); } catch {}
        reject(error);
      });
    });
  } finally { database.close(); }
}

const empty = (status) => new Response(null, { status, headers: { "cache-control": "no-store" } });
const bytes = (body, type) => new Response(body, { status: 200, headers: { "content-type": type, "cache-control": "no-store" } });
const json = (status, body) => new Response(`${JSON.stringify(body)}\n`, { status, headers: { "content-type": "application/json", "cache-control": "no-store" } });
const hex = (buffer) => Array.from(new Uint8Array(buffer), (byte) => byte.toString(16).padStart(2, "0")).join("");

/** 💾️ `/semio-backbone`: the latest archive of one document, and the reserve, stage, publish and retire steps of its first copy. */
async function backbone(request, url) {
  const uri = url.searchParams.get("uri");
  if (!uri) return empty(400);
  const key = `${uri}\n${url.searchParams.get("documentId") ?? "studio"}`;
  const action = url.pathname.startsWith("/semio-backbone/canonical-bootstrap/") ? url.pathname.slice("/semio-backbone/canonical-bootstrap/".length) : null;
  if (action === null && request.method === "GET") {
    const found = await transact("readonly", async ({ get }) => {
      const owner = await get("owners", key);
      if (owner && owner.state !== "generic") return { body: owner.state === "published" ? owner.archive : undefined };
      return { body: await get("documents", key) };
    });
    return found.body ? bytes(found.body, "application/octet-stream") : empty(204);
  }
  const body = await request.arrayBuffer();
  if (body.byteLength > LIMIT) return empty(413);
  if (action === null && request.method === "PUT") {
    const done = await transact("readwrite", async ({ get, put, refuse }) => {
      const owner = await get("owners", key);
      if (owner?.state === "reserved" || owner?.state === "published") return refuse(409);
      if (owner?.state === "retired") put("owners", key, { epoch: owner.epoch, state: "generic" });
      put("documents", key, body);
      return { status: 200 };
    }).catch((error) => (error?.status ? error : Promise.reject(error)));
    if (done.status === 200) announce(uri);
    return done.status === 200 ? bytes(new Uint8Array(), "application/octet-stream") : empty(done.status);
  }
  if (action === "reserve" && request.method === "POST") {
    const reserve = JSON.parse(new TextDecoder().decode(body));
    const capability = hex(crypto.getRandomValues(new Uint8Array(32)));
    const epoch = await transact("readwrite", async ({ get, put }) => {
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
  const done = await transact("readwrite", async ({ get, put, refuse }) => {
    const owner = await get("owners", key);
    const current = owner && owner.epoch === epoch && owner.capability === capability;
    if (!current || (action === "retire" ? !["reserved", "published"].includes(owner.state) : owner.state !== "reserved")) return refuse(409);
    if (action === "publish" && !owner.archive) return refuse(409);
    if (action === "stage") put("owners", key, { ...owner, archive: body });
    if (action === "publish") put("owners", key, { ...owner, state: "published" });
    if (action === "retire") put("owners", key, { epoch, capability, state: "retired" });
    return { status: 204 };
  }).catch((error) => (error?.status ? error : Promise.reject(error)));
  if (done.status === 204 && action === "publish") announce(uri);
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
  const cache = await globalThis.caches?.open(PARTS_CACHE).catch(() => null);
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

/** 🔤️ One spelling of a path; a malformed escape stays as written and goes to the network. */
const decoded = (path) => { try { return decodeURIComponent(path); } catch { return path; } };

/** 🧭️ The local answer for one address of this origin, or `null` when the request goes to the network. */
function local(url) {
  if (url.origin !== location.origin) return null;
  if (url.pathname === "/semio-backbone" || url.pathname.startsWith("/semio-backbone/")) return (request) => backbone(request, url).catch(failed);
  if (url.pathname === "/semio-blob" || url.pathname.startsWith("/semio-blob/")) return (request) => blob(request, url).catch(failed);
  const file = SITE.files.find((row) => decoded(row.path) === decoded(url.pathname));
  return file ? () => Promise.resolve(joined(file)) : null;
}

globalThis.fetch = (input, init) => {
  const address = input instanceof Request ? input.url : String(input);
  const answer = local(new URL(address, location.href));
  return answer ? answer(new Request(input instanceof Request ? input : new URL(address, location.href), init)) : network(input, init);
};
})();
