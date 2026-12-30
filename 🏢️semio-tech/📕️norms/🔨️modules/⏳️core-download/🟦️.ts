/** ⏳️ Prepares the selected components' compressed cores before the shell boots. */
import { createTransientCoreCacheV1 } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️cores/📥️transient/🟦️.ts";
import { NORMS_MODULES_ROUTE, NORMS_SITE_CATALOG_PATH, parseNormsSiteCatalogV1, type NormsSiteCatalogV1 } from "../🧾️site-catalog/🟦️.ts";

export type NormsDownloadProgress = Readonly<{ loaded: number; total: number }>;

/** 📏️ The received share of a download in whole percent; a transfer the server already decoded never exceeds 100. */
export function normsDownloadPercent({ loaded, total }: NormsDownloadProgress): number {
  return total <= 0 ? 0 : Math.min(100, Math.floor((loaded / total) * 100));
}

function checkedCore(response: Response, path: string, expected: number, signal: AbortSignal, progress: (bytes: number) => void) {
  if (!response.body) throw new Error(`Empty response body: ${path}`);
  let bytes = 0, failure: Error | undefined, complete = false, active = true;
  const invalid = () => failure = new Error(`Invalid core byte count for ${path}: expected ${expected}, received ${bytes}`);
  const body = response.body.pipeThrough(new TransformStream<Uint8Array, Uint8Array>({
    transform(chunk, controller) {
      signal.throwIfAborted();
      bytes += chunk.byteLength;
      if (bytes > expected) throw invalid();
      if (active) progress(chunk.byteLength);
      controller.enqueue(chunk);
    },
    flush() { if (bytes !== expected) throw invalid(); complete = true; },
  }), { signal });
  return { response: new Response(body, { status: response.status, statusText: response.statusText, headers: response.headers }), error: () => failure, complete: () => complete, stop: () => { active = false; } };
}

async function drainCore(response: Response, signal: AbortSignal): Promise<void> {
  const reader = response.body!.getReader();
  try { for (;;) { const chunk = await reader.read(); signal.throwIfAborted(); if (chunk.done) return; } }
  finally { reader.releaseLock(); }
}

const lastCatalogByTransport = new WeakMap<typeof fetch, Readonly<{ url: string; catalog: NormsSiteCatalogV1 }>>();

/** 📥️ Fetches every core of the selected plugins named by the catalog below `base`, reporting the received bytes. */
export async function downloadNormsCores(base: string, pluginIds: readonly string[], signal: AbortSignal, progress: (state: NormsDownloadProgress) => void, request: typeof fetch = fetch, cacheVersion?: string | number): Promise<void> {
  const admit = (response: Response): Response => { if (!response.ok) throw new Error(`${response.status} ${response.url}`); return response; };
  signal.throwIfAborted();
  const catalogUrl = new URL(NORMS_SITE_CATALOG_PATH, base);
  if (cacheVersion !== undefined) catalogUrl.searchParams.set("v", String(cacheVersion));
  const previous = cacheVersion === undefined ? undefined : lastCatalogByTransport.get(request);
  const retained = previous?.url === catalogUrl.href ? previous.catalog : undefined;
  const catalog = retained ?? parseNormsSiteCatalogV1(await admit(await request(catalogUrl, { signal })).json());
  signal.throwIfAborted();
  if (cacheVersion !== undefined && retained === undefined) lastCatalogByTransport.set(request, { url: catalogUrl.href, catalog });
  const modules = [...new Set(pluginIds)].map(pluginId => {
    const module = catalog.modules.find(row => row.pluginId === pluginId);
    if (!module) throw new Error(`The catalog names no module ${pluginId}`);
    return module;
  });
  if (!modules.length) throw new Error("No Norms modules selected");
  const files = modules.flatMap(module => module.files);
  const total = files.reduce((sum, file) => sum + file.bytes, 0);
  let loaded = 0;
  const transient = createTransientCoreCacheV1(globalThis.location?.origin ?? "");
  let reported = 0;
  const report = () => { reported = Math.max(reported, loaded); progress({ loaded: reported, total }); };
  const stored: string[] = [];
  let complete = false;
  report();
  try {
    for (const file of files) {
      signal.throwIfAborted();
      const url = new URL(`${NORMS_MODULES_ROUTE}/${file.path}`, base);
      if (cacheVersion !== undefined) url.searchParams.set("v", String(cacheVersion));
      const cached = await transient.read(url.href);
      signal.throwIfAborted();
      if (cached) {
        if (cached.body && cached.headers.get("x-semio-verified-length") === String(file.bytes)) {
          void cached.body.cancel().catch(() => undefined);
          loaded += file.bytes;
          report();
          continue;
        }
        if (cached.body) void cached.body.cancel().catch(() => undefined);
        await transient.remove(url.href);
        signal.throwIfAborted();
      }
      let response = admit(await request(url, { signal }));
      signal.throwIfAborted();
      const start = loaded;
      const count = (bytes: number) => { loaded += bytes; report(); };
      let checked = checkedCore(response, file.path, file.bytes, signal, count);
      if (await transient.write(url.href, checked.response, signal, () => {}, file.bytes)) {
        stored.push(url.href);
        signal.throwIfAborted();
        if (!checked.complete()) throw new Error(`Incomplete core byte count for ${file.path}`);
        continue;
      }
      if (checked.error()) throw checked.error();
      signal.throwIfAborted();
      if (checked.response.bodyUsed || checked.response.body!.locked) {
        checked.stop();
        loaded = start;
        response = admit(await request(url, { signal }));
        checked = checkedCore(response, file.path, file.bytes, signal, count);
      }
      await drainCore(checked.response, signal);
    }
    signal.throwIfAborted();
    complete = true;
  } finally {
    if (!complete) await Promise.all(stored.map((url) => transient.remove(url)));
  }
}
