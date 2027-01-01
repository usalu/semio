/** 🚥️ Boot progress of a browser host: the page shows it before any bundle runs, workers report their large downloads to it.
 * @see ../🖱️ui/🎨️styling/🏗️builder/🌐️vite/🚥️boot-progress/🟦️.ts */
import texts from "./🔣️.json" with { type: "json" };

/** 🧰️ A browser feature a host can require before it starts. */
export type BootRequirement = keyof typeof texts.languages.en.requirements;

/** 📦️ One file the first screen waits for: its path below the site root and its size in bytes. */
export type BootFile = readonly [path: string, bytes: number];

/** ⚙️ What the page script of one host is configured with. */
export type BootProgressConfig = {
  readonly files: readonly BootFile[];
  readonly requirements: readonly BootRequirement[];
  readonly ready: string;
  readonly channel: string;
  readonly planEvent: string;
  readonly languages: Record<string, Record<string, unknown>>;
};

/** 🩹️ Set for one reload to start an application without restoring, and without touching, what it has saved. */
export const BOOT_WITHOUT_SAVED_KEY = "semio.boot.without-saved";

let withoutSaved: boolean | undefined;

/** 🩹️ Whether this page load was asked to leave saved documents alone; the request is spent by the first read. */
export function bootWithoutSavedV1(): boolean {
  if (withoutSaved === undefined) {
    try {
      withoutSaved = globalThis.sessionStorage.getItem(BOOT_WITHOUT_SAVED_KEY) !== null;
      globalThis.sessionStorage.removeItem(BOOT_WITHOUT_SAVED_KEY);
    } catch {
      withoutSaved = false;
    }
  }
  return withoutSaved;
}

/** 🚪️ What marks the React shell usable: a rendered program surface, or any state that names why there is none. */
export const BOOT_READY_SHELL = ["[data-ui-node-id]", "[data-semio-window-fault]", "[data-plugin-recovery]", "[data-shell-route-not-found]", "[data-semio-bootstrap-status][role=alert]"].map((marker) => `#root ${marker}`).join(", ");

export const BOOT_PROGRESS_CHANNEL: string = texts.channel;
export const BOOT_PROGRESS_LANGUAGES = texts.languages;

/** 📍 Updates the current page’s byte total once its required plugin modules are known. */
export function announceBootProgressModulesV1(moduleUrls: readonly string[]): void {
  if (typeof window !== "undefined") window.dispatchEvent(new CustomEvent(texts.planEvent, { detail: moduleUrls }));
}

/** 🌍️ The offered languages to speak: the first preferred one that is offered, else every offered one. */
export function bootLanguages(preferred: readonly string[], offered: readonly string[]): string[] {
  for (const tag of preferred) {
    const language = String(tag).toLowerCase().split("-")[0]!;
    if (offered.indexOf(language) >= 0) return [language];
  }
  return offered.slice();
}

/** 📊️ Loaded and total bytes of the awaited files and their whole percentage; `null` percentage without files. */
export function bootProgressTotals(files: readonly BootFile[], loaded: Readonly<Record<string, number>>): { loaded: number; total: number; percent: number | null } {
  let done = 0;
  let total = 0;
  for (const [path, bytes] of files) {
    total += bytes;
    done += Math.min(loaded[path] || 0, bytes);
  }
  return { loaded: done, total, percent: total > 0 ? Math.floor((done / total) * 100) : null };
}

/** 🔎️ The required features the given global scope lacks, in the order they are required. */
export function missingBootRequirements(required: readonly string[], scope: any): string[] {
  const present: Record<string, () => unknown> = {
    webassembly: () => typeof scope.WebAssembly?.instantiate === "function",
    jspi: () => typeof scope.WebAssembly?.Suspending === "function" && typeof scope.WebAssembly?.promising === "function",
    workers: () => typeof scope.Worker === "function",
    decompression: () => typeof scope.DecompressionStream === "function",
    webgl2: () => scope.document.createElement("canvas").getContext("webgl2"),
    "secure-context": () => scope.crypto?.subtle,
  };
  return required.filter((requirement) => {
    try {
      return !present[requirement]!();
    } catch {
      return true;
    }
  });
}

/** 📡️ The response of `request`, reporting its downloaded bytes under `url` while it is read, and its failure: refused, unreachable or cut off. */
export async function trackBootDownload(url: string, request: Response | PromiseLike<Response>, channel: string): Promise<Response> {
  if (typeof BroadcastChannel !== "function" || typeof ReadableStream !== "function") return request;
  const report = (message: { loaded: number } | { failed: true }) => {
    const port = new BroadcastChannel(channel);
    port.postMessage({ url, ...message });
    port.close();
  };
  const failing = (error: unknown): never => {
    report({ failed: true });
    throw error;
  };
  const response = await Promise.resolve(request).catch(failing);
  if (!response.ok) report({ failed: true });
  if (!response.ok || !response.body) return response;
  const reader = response.body.getReader();
  let loaded = 0;
  let reported = 0;
  const counted = new ReadableStream<Uint8Array>({
    async pull(controller) {
      const chunk = await reader.read().catch(failing);
      if (chunk.done) {
        report({ loaded });
        controller.close();
        return;
      }
      loaded += chunk.value.byteLength;
      if (loaded - reported >= 131072) {
        reported = loaded;
        report({ loaded });
      }
      controller.enqueue(chunk.value);
    },
    cancel: (reason) => reader.cancel(reason),
  });
  return new Response(counted, { status: response.status, statusText: response.statusText, headers: response.headers });
}

/** 🎬️ Runs in the page: names what is missing, else shows the progress until the `ready` element exists. Self-contained apart from its arguments. */
export function bootProgressRuntime(config: BootProgressConfig, scope: any, speak: typeof bootLanguages, totals: typeof bootProgressTotals, lacking: typeof missingBootRequirements): void {
  const page = scope.document;
  let stored: string | null = null;
  try {
    const log = JSON.parse(JSON.parse(scope.localStorage.getItem("semio.os.config")).preferences["os.config.ui-preferences"]);
    for (const event of log.events) if (event?.mutation === "setLocale") stored = event.locale || null;
  } catch {}
  const languages = speak((stored ? [stored] : []).concat(scope.navigator.languages || []), Object.keys(config.languages));
  const title = String(page.title);
  const text = (key: string, values: Record<string, (language: string) => string> = {}) =>
    languages.map((language) => String(config.languages[language]![key]).replace(/\{(\w+)\}/g, (_, name) => (name === "title" ? title : values[name]!(language)))).join(" · ");
  const element = (tag: string, style: string, parent: any) => {
    const node = page.createElement(tag);
    node.style.cssText = style;
    parent.appendChild(node);
    return node;
  };
  const full = "visibility:visible;position:fixed;inset:0;z-index:2147483647;display:flex;align-items:center;justify-content:center;background:inherit;color:inherit;font:14px system-ui,sans-serif;text-align:center";
  const docked = "visibility:visible;position:fixed;left:0;right:0;bottom:48px;z-index:2147483647;display:flex;justify-content:center;pointer-events:none;font:14px system-ui,sans-serif;text-align:center";
  const overlay = element("div", full, page.body);
  overlay.id = "semio-boot";
  if (languages.length === 1) overlay.lang = languages[0];
  const card = element("div", "width:min(28rem,90vw);padding:16px;border:1px solid;border-radius:8px;background:Canvas;color:CanvasText", overlay);
  const heading = element("p", "margin:0 0 8px", card);
  const missing = lacking(config.requirements, scope);
  if (missing.length > 0) {
    page.documentElement.setAttribute("data-semio-browser-support", "none");
    overlay.setAttribute("data-semio", "unsupported-browser");
    overlay.setAttribute("role", "alert");
    heading.textContent = text("unsupported", { missing: (language) => missing.map((name) => (config.languages[language]!.requirements as Record<string, string>)[name]).join(", ") });
    return;
  }
  overlay.setAttribute("role", "status");
  heading.textContent = text("loading");
  const bar = element("progress", "width:100%;accent-color:#ff344f", card);
  bar.max = 100;
  bar.setAttribute("aria-label", heading.textContent);
  const detail = element("p", "margin:8px 0 0;font-variant-numeric:tabular-nums", card);
  const loaded: Record<string, number> = {};
  let files = config.files;
  const render = () => {
    const state = totals(files, loaded);
    if (state.percent === null) {
      bar.removeAttribute("value");
      detail.textContent = "";
      return;
    }
    bar.value = state.percent;
    const megabytes = (bytes: number) => (language: string) => (bytes / 1e6).toLocaleString(language, { minimumFractionDigits: 1, maximumFractionDigits: 1 });
    detail.textContent = state.percent + " % · " + text("amount", { loaded: megabytes(state.loaded), total: megabytes(state.total) });
  };
  const count = (url: string, bytes: number | null) => {
    const path = decodeURIComponent(new scope.URL(url, page.baseURI).pathname);
    for (const [file, size] of config.files) if (path.endsWith("/" + file)) loaded[file] = Math.max(loaded[file] || 0, bytes === null ? size : bytes);
    render();
  };
  const moduleRoot = "🔌️plugin-modules/";
  const updateModulePlan = ({ detail: urls }: CustomEvent<unknown>) => {
    if (!Array.isArray(urls) || !urls.every((url) => typeof url === "string")) return;
    const required = new Set<string>();
    for (const url of urls) {
      try {
        const absolute = new scope.URL(url, page.baseURI);
        if (absolute.origin !== scope.location.origin) continue;
        const path = decodeURIComponent(absolute.pathname);
        const start = path.lastIndexOf("/" + moduleRoot);
        if (start < 0) continue;
        const plugin = path.slice(start + moduleRoot.length + 1).split("/")[0];
        if (plugin) required.add(plugin);
      } catch {
        continue;
      }
    }
    if (urls.length && !required.size) return;
    files = config.files.filter(([file]) => !file.startsWith(moduleRoot) || required.has(file.slice(moduleRoot.length).split("/")[0]!));
    render();
  };
  scope.addEventListener(config.planEvent, updateModulePlan);
  render();
  const resources = typeof scope.PerformanceObserver === "function" ? new scope.PerformanceObserver((list: any) => {
    for (const entry of list.getEntries()) if (entry.initiatorType !== "fetch") count(entry.name, null);
  }) : undefined;
  resources?.observe({ type: "resource", buffered: true });
  const port = typeof scope.BroadcastChannel === "function" ? new scope.BroadcastChannel(config.channel) : null;
  const fail = () => {
    overlay.setAttribute("role", "alert");
    overlay.style.cssText = full;
    heading.textContent = text("failed");
    bar.remove();
    detail.textContent = "";
    const reload = element("button", "margin-top:8px;padding:4px 12px;border:1px solid;border-radius:4px;cursor:pointer;pointer-events:auto", card);
    reload.textContent = text("reload");
    reload.onclick = () => scope.location.reload();
    stop();
  };
  const failedAsset = (event: any) => {
    const target = event.target;
    if (target?.tagName === "SCRIPT" || (target?.tagName === "LINK" && target.relList.contains("stylesheet"))) fail();
  };
  if (port)
    port.onmessage = (event: any) => {
      if (event.data.failed) fail();
      else count(event.data.url, event.data.loaded);
    };
  scope.addEventListener("error", failedAsset, true);
  let handedOff = false;
  const watch = new scope.MutationObserver(() => {
    if (page.querySelector(config.ready)) {
      stop();
      overlay.remove();
    } else if (page.querySelector("body > section[data-semio=packed-load]")) {
      handedOff = true;
      overlay.style.display = "none";
    } else if (!handedOff && overlay.style.pointerEvents !== "none" && page.getElementById("root")?.childElementCount) overlay.style.cssText = docked;
  });
  watch.observe(page.documentElement, { subtree: true, childList: true });
  function stop() {
    watch.disconnect();
    resources?.disconnect();
    port?.close();
    scope.removeEventListener("error", failedAsset, true);
    scope.removeEventListener(config.planEvent, updateModulePlan);
  }
}

/** 🫙️ A browser that refuses storage (blocked site data) throws on the first access and the page never starts. Then the page gets memory in its place, loses its
 * database as a browser without one does, and runs on; it says itself that nothing is kept. Such a browser also refuses named locks; with nothing shared between
 * tabs, locks of this page alone do. Self-contained: it runs inline before everything else. */
export function replaceRefusedStorage(scope: any): boolean {
  try {
    void scope.localStorage.length;
    scope.indexedDB?.open("semio-storage-probe");
    return false;
  } catch {
    const memory = () => {
      const held = new Map<string, string>();
      return {
        get length() {
          return held.size;
        },
        key: (index: number) => [...held.keys()][index] ?? null,
        getItem: (name: string) => held.get(String(name)) ?? null,
        setItem: (name: string, value: string) => void held.set(String(name), String(value)),
        removeItem: (name: string) => void held.delete(String(name)),
        clear: () => held.clear(),
      };
    };
    for (const name of ["localStorage", "sessionStorage"]) Object.defineProperty(scope, name, { configurable: true, value: memory() });
    Object.defineProperty(scope, "indexedDB", { configurable: true, value: undefined });
    const taken = new Map<string, Promise<unknown>>();
    const request = (name: string, options: any, task?: (lock: unknown) => unknown): Promise<unknown> => {
      const run = typeof options === "function" ? options : task!;
      const before = taken.get(name);
      if (before && options?.ifAvailable) return Promise.resolve().then(() => run(null));
      const done: Promise<unknown> = Promise.resolve(before).then(() => run({ name, mode: options?.mode ?? "exclusive" }));
      const settled: Promise<unknown> = done.then(
        () => undefined,
        () => undefined,
      );
      taken.set(name, settled);
      void settled.then(() => taken.get(name) === settled && taken.delete(name));
      return done;
    };
    if (scope.navigator) Object.defineProperty(scope.navigator, "locks", { configurable: true, value: { request, query: async () => ({ held: [], pending: [] }) } });
    return true;
  }
}

/** 🧬️ The inline page script of one host; `files` is the literal the build replaces once it knows the sizes. */
export function bootProgressScript(requirements: readonly BootRequirement[], ready: string, files: string): string {
  const config = `{files:${files},requirements:${JSON.stringify(requirements)},ready:${JSON.stringify(ready)},channel:${JSON.stringify(texts.channel)},planEvent:${JSON.stringify(texts.planEvent)},languages:${JSON.stringify(texts.languages)}}`;
  return `(${replaceRefusedStorage.toString()})(window);(${bootProgressRuntime.toString()})(${config},window,${bootLanguages.toString()},${bootProgressTotals.toString()},${missingBootRequirements.toString()});`;
}
