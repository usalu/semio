/** 🚀️ The first page code of a static site: checks what the browser offers, fetches the split program with visible progress and a retry, then starts the application. */
import { cachedStaticSitePartV1, STATIC_SITE_PARTS_CACHE, openStaticSitePartCacheV1, readStaticSitePartV1, staticSitePartCacheV1, type StaticSiteManifest } from "../🛰️routes/🟦️.ts";
import texts from "./🔣️.json" with { type: "json" };
import { showBootFailureV1 } from "./🚨️failure/🟦️.ts";

type Key = keyof typeof texts.en;
type Language = keyof typeof texts;
type Panel = Readonly<{ root: HTMLElement; bar: HTMLProgressElement; say(value: string): void }>;
const STORAGE_PROBE_MS = 10_000;

/** 🗣️ The first supported language of the browser; none is preferred, so an unsupported one reads every language. */
export function staticBootText(languages: readonly string[], key: Key): string {
  const language = languages.map(tag => tag.slice(0, 2).toLowerCase()).find((tag): tag is Language => tag in texts);
  return language ? texts[language][key] : `${texts.en[key]} / ${texts.de[key]}`;
}

export function startStaticSiteV1(site: StaticSiteManifest): Promise<void> {
  const text = (key: Key): string => staticBootText(navigator.languages ?? [navigator.language], key);
  const megabytes = (count: number): string => `${(count / 1e6).toFixed(0)} MB`;

  function panel(): Panel {
    const root = document.createElement("div"), label = document.createElement("div"), bar = document.createElement("progress");
    root.id = "semio-loader";
    label.setAttribute("role", "status");
    bar.setAttribute("aria-label", text("load"));
    root.style.cssText = "position:fixed;inset:0;z-index:2147483647;display:flex;flex-direction:column;gap:12px;align-items:center;justify-content:center;font:16px system-ui,sans-serif;background:light-dark(#f7f3e3,#001117);color:light-dark(#001117,#f7f3e3);color-scheme:light dark;padding:24px;text-align:center";
    bar.style.cssText = "width:min(320px,80vw);accent-color:#ff344f";
    root.append(label, bar);
    document.body.append(root);
    let spoken = "";
    return { root, bar, say: value => {
      if (value === spoken) return;
      spoken = value;
      label.textContent = value;
    } };
  }

  function button(parent: HTMLElement, label: string, run: (element: HTMLButtonElement) => void): HTMLButtonElement {
    const element = document.createElement("button");
    element.type = "button";
    element.textContent = label;
    element.style.cssText = "font:inherit;padding:8px 16px;min-height:44px";
    element.onclick = () => run(element);
    parent.append(element);
    return element;
  }

  /** 🔬️ The first missing requirement of this browser: stack switching, the gzip decoder and writable storage. */
  async function missing(): Promise<"unsupported" | "storage" | "storageBusy" | undefined> {
    const wasm = WebAssembly as unknown as { Suspending?: unknown; promising?: unknown };
    if (typeof wasm.Suspending !== "function" || typeof wasm.promising !== "function" || typeof DecompressionStream === "undefined") return "unsupported";
    try {
      return await new Promise<"storage" | "storageBusy" | undefined>(resolve => {
        const request = indexedDB.open("semio-probe");
        const finish = (problem?: "storage" | "storageBusy"): void => {
          clearTimeout(timer);
          resolve(problem);
        };
        const timer = setTimeout(() => finish("storageBusy"), STORAGE_PROBE_MS);
        request.onblocked = () => finish("storageBusy");
        request.onerror = () => finish("storage");
        request.onsuccess = () => { request.result.close(); finish(); };
      });
    } catch { return "storage"; }
  }

  /** 📥️ Fetches every part that is not yet cached and reports the bytes as they arrive. */
  async function download(view: Panel, controller: AbortController): Promise<void> {
    const allParts = site.files.flatMap(file => file.parts);
    const parts = [...new Map(site.files.filter(file => file.load !== "on-demand").flatMap(file => file.parts.map(part => [part.path, part] as const))).values()];
    const total = parts.reduce((sum, row) => sum + row.bytes, 0), { signal } = controller;
    const first = parts[0];
    if (!first) return;
    const cacheName = staticSitePartCacheV1(first.path).name;
    const cache = await openStaticSitePartCacheV1(globalThis, cacheName);
    if (cacheName === STATIC_SITE_PARTS_CACHE) {
      const wanted = new Set(allParts.map(row => row.path));
      for (const request of (await cache?.keys().catch(() => [])) ?? []) {
        signal.throwIfAborted();
        if (!wanted.has(new URL(request.url).pathname)) await cache?.delete(request).catch(() => false);
      }
    }
    let received = 0;
    view.bar.max = total;
    const show = (): void => { view.bar.value = received; view.say(`${text("load")}: ${megabytes(received)} ${text("of")} ${megabytes(total)}`); };
    const queue = parts.values();
    const worker = async (): Promise<void> => {
      try {
        for (const row of queue) {
          signal.throwIfAborted();
          const { key } = staticSitePartCacheV1(row.path);
          const cached = await cachedStaticSitePartV1(row, cache, signal);
          if (cached) { received += row.bytes; show(); continue; }
          const payload = await readStaticSitePartV1(row, await fetch(row.path, { signal }), bytes => {
            signal.throwIfAborted();
            received += bytes;
            show();
          }, globalThis.crypto, signal);
          signal.throwIfAborted();
          await cache?.put(key, new Response(payload, { headers: { "content-type": "application/gzip" } })).catch(() => undefined);
        }
      } catch (error) { controller.abort(error); }
    };
    show();
    await Promise.all([worker(), worker()]);
    signal.throwIfAborted();
  }

  /** 👥️ Says when another tab holds the same site, without covering the application. */
  async function announceSecondTab(document: Document): Promise<void> {
    const locks = navigator.locks;
    if (!locks) return;
    const name = "semio-static-site";
    await locks.request(name, { mode: "shared" }, async () => {
      const state = await locks.query().catch(() => undefined);
      if ((state?.held?.filter(lock => lock.name === name).length ?? 0) > 1) {
        const notice = document.createElement("div");
        notice.id = "semio-second-tab";
        notice.setAttribute("role", "alert");
        notice.style.cssText = "position:fixed;left:8px;right:8px;bottom:8px;z-index:2147483646;display:flex;gap:12px;align-items:center;justify-content:center;font:14px system-ui,sans-serif;background:Canvas;color:CanvasText;color-scheme:light dark;border:1px solid CanvasText;padding:8px 12px";
        notice.textContent = text("second");
        button(notice, text("dismiss"), () => notice.remove());
        document.body.append(notice);
      }
      await new Promise<never>(() => undefined);
    });
  }

  async function load(view: Panel): Promise<void> {
    try {
      view.say(text("start"));
      if (site.files.some(file => file.load !== "on-demand" && file.parts.length)) {
        const controller = new AbortController(), paused = new DOMException("Download paused", "AbortError");
        const cancel = button(view.root, text("pause"), () => controller.abort(paused));
        try {
          await download(view, controller);
        } catch (error) {
          if (error !== paused) throw error;
          view.bar.hidden = true;
          view.say(text("paused"));
          const resume = button(view.root, text("resume"), element => {
            element.remove();
            view.bar.hidden = false;
            void load(view);
          });
          resume.focus();
          return;
        } finally { cancel.remove(); }
      }
      view.bar.removeAttribute("value");
      view.say(text("start"));
      const since = performance.now(), tick = setInterval(() => view.say(`${text("start")} … ${Math.round((performance.now() - since) / 1000)} s`), 1000);
      try {
        for (const source of site.entries) await import(source);
      } finally {
        clearInterval(tick);
      }
      view.root.remove();
      void announceSecondTab(view.root.ownerDocument).catch(() => undefined);
    } catch (error) {
      console.error(error);
      showBootFailureV1(view.root, error, { text, saved: document.documentElement.hasAttribute("data-semio-os-saved"), reload: () => location.reload(), storage: { setItem: (key, value) => sessionStorage.setItem(key, value) }, copy: (value) => navigator.clipboard.writeText(value) });
    }
  }

  return (async () => {
    const view = panel();
    view.say(text("start"));
    const lack = await missing();
    if (lack) {
      view.bar.remove();
      view.say(text(lack));
      if (lack !== "unsupported") button(view.root, text("retry"), () => location.reload()).focus();
      return;
    }
    const begin = () => {
      void Promise.resolve().then(() => navigator.storage?.persist?.()).catch(() => undefined);
      if (site.files.some(file => file.load !== "on-demand" && file.parts.length)) {
        for (const source of site.entries) {
          const entry = document.createElement("link");
          entry.rel = "modulepreload";
          entry.href = source;
          document.head.append(entry);
        }
      }
      return load(view);
    };
    if (!((navigator as { deviceMemory?: number }).deviceMemory! < 4)) return begin();
    view.say(text("memory"));
    button(view.root, text("anyway"), element => { element.remove(); void begin(); });
  })();
}
