/** 🛰️ The local routes of a static site, installed in the page and in every worker: documents and blobs live in IndexedDB and large program files are joined from compressed parts. No server and no service worker is involved. */

export type StaticSitePart = Readonly<{ path: string; bytes: number }>;
export type StaticSiteSplitFile = Readonly<{ path: string; type: string; bytes: number; sha256: string; parts: readonly StaticSitePart[] }>;
export type StaticSiteManifest = Readonly<{ version: 1; files: readonly StaticSiteSplitFile[]; entries: readonly string[] }>;

export const STATIC_SITE_DATABASE = "semio-static-store";
export const STATIC_SITE_PARTS_CACHE = "semio-parts";
const LIMIT = 256 * 1024 * 1024;
const STORES = ["documents", "owners", "blobs"];

type Scope = typeof globalThis & { __semioRoutes?: true };
type Row = Readonly<{ revision: number; body: ArrayBuffer }>;
type Owner = Readonly<{ epoch: number; state: "reserved" | "published" | "retired" | "generic"; capability?: string; archive?: ArrayBuffer }>;
type Store = Readonly<{ get<T>(store: string, key: string): Promise<T | undefined>; put(store: string, key: string, value: unknown): void; refuse(status: number): never }>;

class Refusal extends Error {
  constructor(readonly status: number) { super(`refused ${status}`); }
}

/** 🧭️ Replaces `fetch` of one page or worker so the site's own addresses are answered locally; installing twice does nothing.
 * A document is overwritten only by a context that has read or written its latest revision, so a second tab never silently destroys the first one's work (`409`). */
export function installStaticRoutesV1(site: StaticSiteManifest, scope: Scope = globalThis): void {
  if (scope.__semioRoutes) return;
  scope.__semioRoutes = true;
  const network = scope.fetch.bind(scope), seen = new Map<string, number>();

  const empty = (status: number): Response => new Response(null, { status, headers: { "cache-control": "no-store" } });
  const bytes = (body: BodyInit, type: string): Response => new Response(body, { status: 200, headers: { "content-type": type, "cache-control": "no-store" } });
  const json = (status: number, body: unknown): Response => new Response(`${JSON.stringify(body)}\n`, { status, headers: { "content-type": "application/json", "cache-control": "no-store" } });

  const open = (): Promise<IDBDatabase> => new Promise((resolve, reject) => {
    const request = scope.indexedDB.open(STATIC_SITE_DATABASE, 1);
    request.onupgradeneeded = () => { for (const name of STORES) request.result.createObjectStore(name); };
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
  });

  /** 🧾️ One transaction, answered once it is durable; a thrown refusal aborts it. */
  async function transact<T>(mode: IDBTransactionMode, body: (store: Store) => Promise<T>): Promise<T> {
    const database = await open();
    try {
      return await new Promise<T>((resolve, reject) => {
        const transaction = database.transaction(STORES, mode, { durability: "strict" });
        let answer: T, failure: unknown;
        transaction.oncomplete = () => resolve(answer);
        transaction.onerror = transaction.onabort = () => reject(failure ?? transaction.error);
        const store: Store = {
          get: <V>(name: string, key: string) => new Promise<V | undefined>(ready => { const request = transaction.objectStore(name).get(key); request.onsuccess = () => ready(request.result as V | undefined); }),
          put: (name, key, value) => void transaction.objectStore(name).put(value, key),
          refuse: status => { throw new Refusal(status); },
        };
        body(store).then(value => { answer = value; }, error => { failure = error; transaction.abort(); });
      });
    } finally { database.close(); }
  }

  const unchanged = (key: string, row: Row | undefined): boolean => (seen.get(key) ?? 0) === (row?.revision ?? 0);

  async function backbone(request: Request, url: URL): Promise<Response> {
    const uri = url.searchParams.get("uri");
    if (!uri) return empty(400);
    const key = `${uri}\n${url.searchParams.get("documentId") ?? "studio"}`;
    const prefix = "/semio-backbone/canonical-bootstrap/";
    const action = url.pathname.startsWith(prefix) ? url.pathname.slice(prefix.length) : null;
    if (action === null && request.method === "GET") {
      const found = await transact("readonly", async store => ({ owner: await store.get<Owner>("owners", key), row: await store.get<Row>("documents", key) }));
      seen.set(key, found.row?.revision ?? 0);
      const hidden = found.owner && found.owner.state !== "generic" && found.owner.state !== "published";
      return found.row && !hidden ? bytes(found.row.body, "application/octet-stream") : empty(204);
    }
    const body = await request.arrayBuffer();
    if (body.byteLength > LIMIT) return empty(413);
    if (action === null && request.method === "PUT") {
      const revision = await transact("readwrite", async store => {
        const owner = await store.get<Owner>("owners", key), row = await store.get<Row>("documents", key);
        if (owner?.state === "reserved" || owner?.state === "published" || !unchanged(key, row)) store.refuse(409);
        const next = (row?.revision ?? 0) + 1;
        if (owner?.state === "retired") store.put("owners", key, { epoch: owner.epoch, state: "generic" });
        store.put("documents", key, { revision: next, body });
        return next;
      });
      seen.set(key, revision);
      return bytes(new Uint8Array(), "application/octet-stream");
    }
    if (action === "reserve" && request.method === "POST") {
      const capability = Array.from(scope.crypto.getRandomValues(new Uint8Array(32)), byte => byte.toString(16).padStart(2, "0")).join("");
      const epoch = await transact("readwrite", async store => {
        const owner = await store.get<Owner>("owners", key);
        if (!unchanged(key, await store.get<Row>("documents", key))) store.refuse(409);
        const next = (owner?.epoch ?? 0) + 1;
        store.put("owners", key, { epoch: next, capability, state: "reserved" });
        return next;
      });
      return json(201, { schema: "semio.backbone.canonical-bootstrap-folder-mirror-owner/v1", epoch, capability });
    }
    const steps: Record<string, string> = { stage: "PUT", publish: "POST", retire: "POST" };
    if (action === null || steps[action] !== request.method) return empty(405);
    const epoch = Number(request.headers.get("x-semio-canonical-bootstrap-epoch"));
    const capability = (request.headers.get("authorization") ?? "").replace(/^SemioFolderBootstrap /u, "");
    const revision = await transact("readwrite", async store => {
      const owner = await store.get<Owner>("owners", key);
      if (!owner || owner.epoch !== epoch || owner.capability !== capability || (action === "retire" ? owner.state !== "reserved" && owner.state !== "published" : owner.state !== "reserved")) return store.refuse(409);
      if (action === "stage") store.put("owners", key, { ...owner, archive: body });
      if (action === "retire") store.put("owners", key, { epoch, capability, state: "retired" });
      if (action !== "publish") return undefined;
      if (!owner.archive) return store.refuse(409);
      const row = await store.get<Row>("documents", key), next = (row?.revision ?? 0) + 1;
      store.put("documents", key, { revision: next, body: owner.archive });
      store.put("owners", key, { epoch, capability, state: "published" });
      return next;
    });
    if (revision !== undefined) seen.set(key, revision);
    return empty(204);
  }

  async function blob(request: Request, url: URL): Promise<Response> {
    if (request.method === "PUT") {
      const hash = url.searchParams.get("hash");
      if (!hash) return json(422, { code: "blob.hash-mismatch" });
      const body = await request.arrayBuffer(), type = url.searchParams.get("mediaType") ?? "application/octet-stream";
      await transact("readwrite", async store => { if (!await store.get("blobs", hash)) store.put("blobs", hash, { type, body }); });
      return json(200, { hash });
    }
    if (request.method !== "GET") return empty(405);
    const hash = url.pathname.slice("/semio-blob/".length);
    if (!hash) return empty(400);
    const row = await transact("readonly", store => store.get<{ type: string; body: ArrayBuffer }>("blobs", hash));
    return row ? bytes(row.body, row.type) : empty(404);
  }

  /** 📦️ One part of a split file, from the cache or else the network; part names carry their content digest, so a cached part never goes stale. */
  async function part(path: string): Promise<Response> {
    const cache = await scope.caches?.open(STATIC_SITE_PARTS_CACHE).catch(() => undefined);
    const held = await cache?.match(path).catch(() => undefined);
    if (held) return held;
    const response = await network(path);
    if (!response.ok) throw new TypeError(`part ${path} answered ${response.status}`);
    await cache?.put(path, response.clone()).catch(() => undefined);
    return response;
  }

  /** 🧵️ The original file as one stream: its compressed parts in order through the browser's gzip decoder. */
  function joined(file: StaticSiteSplitFile): Response {
    let index = 0, reader: ReadableStreamDefaultReader<Uint8Array> | undefined;
    const parts = new ReadableStream<Uint8Array>({
      async pull(controller) {
        for (;;) {
          if (!reader) {
            if (index === file.parts.length) return controller.close();
            reader = (await part(file.parts[index++]!.path)).body!.getReader();
          }
          const step = await reader.read();
          if (!step.done) return controller.enqueue(step.value);
          reader = undefined;
        }
      },
      cancel: reason => reader?.cancel(reason),
    });
    return new Response(parts.pipeThrough(new DecompressionStream("gzip") as unknown as ReadableWritablePair<Uint8Array, Uint8Array>), { headers: { "content-type": file.type } });
  }

  /** 🚨️ A failed local route as the answer the shell understands; a full browser store is its own status. */
  const failed = (error: unknown): Response => error instanceof Refusal ? empty(error.status) : (error as { name?: string } | null)?.name === "QuotaExceededError" ? json(507, { code: "storage.full" }) : new Response(String(error), { status: 500 });

  function local(url: URL): ((request: Request) => Promise<Response>) | undefined {
    if (url.origin !== scope.location.origin) return undefined;
    if (url.pathname === "/semio-backbone" || url.pathname.startsWith("/semio-backbone/")) return request => backbone(request, url).catch(failed);
    if (url.pathname === "/semio-blob" || url.pathname.startsWith("/semio-blob/")) return request => blob(request, url).catch(failed);
    const file = site.files.find(row => decodeURIComponent(row.path) === decodeURIComponent(url.pathname));
    return file ? async () => joined(file) : undefined;
  }

  scope.fetch = ((input: RequestInfo | URL, init?: RequestInit) => {
    const url = new URL(input instanceof Request ? input.url : String(input), scope.location.href);
    const answer = local(url);
    return answer ? answer(new Request(input instanceof Request ? input : url, init)) : network(input, init);
  }) as typeof fetch;
}
