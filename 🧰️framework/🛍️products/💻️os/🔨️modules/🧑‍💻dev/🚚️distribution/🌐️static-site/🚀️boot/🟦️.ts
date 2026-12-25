/** 🚀️ The first page code of a static site: checks what the browser offers, fetches the split program with visible progress and a retry, then starts the application. */
import { STATIC_SITE_PARTS_CACHE, type StaticSiteManifest } from "../🛰️routes/🟦️.ts";
import texts from "./🔣️.json" with { type: "json" };
import { showBootFailureV1 } from "./🚨️failure/🟦️.ts";

type Key = keyof typeof texts.en;
type Language = keyof typeof texts;
type Panel = Readonly<{ root: HTMLElement; bar: HTMLProgressElement; say(value: string): void }>;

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
    root.setAttribute("role", "status");
    root.style.cssText = "position:fixed;inset:0;z-index:2147483647;display:flex;flex-direction:column;gap:12px;align-items:center;justify-content:center;font:16px system-ui,sans-serif;background:light-dark(#f7f3e3,#001117);color:light-dark(#001117,#f7f3e3);color-scheme:light dark;padding:24px;text-align:center";
    bar.style.cssText = "width:min(320px,80vw);accent-color:#ff344f";
    root.append(label, bar);
    document.body.append(root);
    return { root, bar, say: value => { label.textContent = value; } };
  }

  function button(parent: HTMLElement, label: string, run: (element: HTMLButtonElement) => void): void {
    const element = document.createElement("button");
    element.textContent = label;
    element.style.cssText = "font:inherit;padding:8px 16px";
    element.onclick = () => run(element);
    parent.append(element);
  }

  /** 🔬️ The first missing requirement of this browser: stack switching, the gzip decoder and writable storage. */
  async function missing(): Promise<"unsupported" | "storage" | undefined> {
    const wasm = WebAssembly as unknown as { Suspending?: unknown; promising?: unknown };
    if (typeof wasm.Suspending !== "function" || typeof wasm.promising !== "function" || typeof DecompressionStream === "undefined") return "unsupported";
    try {
      await new Promise<void>((resolve, reject) => { const request = indexedDB.open("semio-probe"); request.onsuccess = () => { request.result.close(); resolve(); }; request.onerror = () => reject(request.error); });
    } catch { return "storage"; }
    return undefined;
  }

  /** 📥️ Fetches every part that is not yet cached and reports the bytes as they arrive. */
  async function download(view: Panel): Promise<void> {
    const parts = site.files.flatMap(file => file.parts), total = parts.reduce((sum, row) => sum + row.bytes, 0);
    const cache = await globalThis.caches?.open(STATIC_SITE_PARTS_CACHE).catch(() => undefined);
    const wanted = new Set(parts.map(row => row.path));
    for (const request of (await cache?.keys()) ?? []) if (!wanted.has(new URL(request.url).pathname)) await cache!.delete(request);
    let received = 0;
    const show = (): void => { view.bar.max = total; view.bar.value = received; view.say(`${text("load")}: ${megabytes(received)} ${text("of")} ${megabytes(total)}`); };
    for (const row of parts) {
      if (await cache?.match(row.path)) { received += row.bytes; show(); continue; }
      const response = await fetch(row.path);
      if (!response.ok) throw new Error(`${response.status} ${row.path}`);
      const reader = response.body!.getReader(), chunks: BlobPart[] = [];
      for (let step = await reader.read(); !step.done; step = await reader.read()) { chunks.push(step.value as BlobPart); received += step.value.length; show(); }
      await cache?.put(row.path, new Response(new Blob(chunks), { headers: { "content-type": "application/gzip" } })).catch(() => undefined);
    }
  }

  /** 👥️ Says when another tab holds the same site, without covering the application. */
  async function announceSecondTab(): Promise<void> {
    const locks = navigator.locks;
    if (!locks) return;
    const name = "semio-static-site";
    const others = (await locks.query()).held?.some(lock => lock.name === name);
    void locks.request(name, { mode: "shared" }, () => new Promise<never>(() => undefined));
    if (!others) return;
    const notice = document.createElement("div");
    notice.id = "semio-second-tab";
    notice.setAttribute("role", "alert");
    notice.style.cssText = "position:fixed;left:8px;right:8px;bottom:8px;z-index:2147483646;display:flex;gap:12px;align-items:center;justify-content:center;font:14px system-ui,sans-serif;background:Canvas;color:CanvasText;color-scheme:light dark;border:1px solid CanvasText;padding:8px 12px";
    notice.textContent = text("second");
    button(notice, text("dismiss"), () => notice.remove());
    document.body.append(notice);
  }

  async function load(view: Panel): Promise<void> {
    try {
      view.say(text("start"));
      await navigator.storage?.persist?.().catch(() => false);
      await download(view);
      view.bar.removeAttribute("value");
      view.say(text("start"));
      const since = performance.now(), tick = setInterval(() => view.say(`${text("start")} … ${Math.round((performance.now() - since) / 1000)} s`), 1000);
      try {
        for (const source of site.entries) await import(source);
      } finally {
        clearInterval(tick);
      }
      view.root.remove();
      await announceSecondTab();
    } catch (error) {
      console.error(error);
      showBootFailureV1(view.root, error, { text, saved: document.documentElement.hasAttribute("data-semio-os-saved"), reload: () => location.reload(), storage: sessionStorage, copy: (value) => navigator.clipboard.writeText(value) });
    }
  }

  return (async () => {
    const view = panel(), lack = await missing();
    if (lack) { view.bar.remove(); return view.say(text(lack)); }
    if (!((navigator as { deviceMemory?: number }).deviceMemory! < 4)) return load(view);
    view.say(text("memory"));
    button(view.root, text("anyway"), element => { element.remove(); void load(view); });
  })();
}
