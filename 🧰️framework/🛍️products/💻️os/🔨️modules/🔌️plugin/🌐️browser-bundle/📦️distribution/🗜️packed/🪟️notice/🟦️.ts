/** 🪟️ The accessible page notice of packed loads: stage, bytes, cancel and retry in English and German.
 * @see ./📖️texts/🔣️.json
 * @see ../📥️loader/🟦️.ts */
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import texts from "./📖️texts/🔣️.json" with { type: "json" };
import type { PackedLoadEvent } from "../📥️loader/🟦️.ts";
import { isPackedDeferredLoadEvent, type PackedDeferredLoadCommand, type PackedDeferredLoadEvent } from "../📨️protocol/🟦️.ts";

type Language = keyof typeof texts;
type TextKey = keyof (typeof texts)["en"];
const watched = new WeakMap<Document, () => void>();
const scopes = new WeakMap<Document, string>();

/** 🪪️ One scope for every shard and notice belonging to this page. */
export function packedLoadScopeV1(page: Document): string {
  const scope = scopes.get(page) ?? globalThis.crypto.randomUUID();
  scopes.set(page, scope);
  return scope;
}
const unfinished = ["loading", "unpacking", "preparing"] as const;

/** 🌍️ The page's language, else the browser's first supported one, else every supported language: none is assumed. */
function languages(page: Document): readonly Language[] {
  for (const tag of [page.documentElement.lang, ...(page.defaultView?.navigator.languages ?? [])]) {
    const language = tag.slice(0, 2).toLowerCase();
    if (language === "en" || language === "de") return [language];
  }
  return ["en", "de"];
}

/** 👀️ Shows the notice while this page's workers load packed cores; answers the function that stops watching. */
export function watchPackedLoadsV1(page: Document, reload: () => void = () => page.defaultView?.location.reload(), scope = packedLoadScopeV1(page)): () => void {
  const active = watched.get(page);
  if (active) return active;
  const channel = new BroadcastChannel(schema.$defs.PackedSitePolicyV1.const.channel + ":" + scope);
  const files = new Map<string, PackedLoadEvent>();
  const operations = new Map<string, { event: PackedDeferredLoadEvent; terminal: boolean; commandedAttempt: number | null; commandedAction?: "retry" | "cancel"; view?: ReturnType<typeof openDeferred> }>();
  let notice: { root: HTMLElement; title: HTMLElement; status: HTMLElement; bar: HTMLProgressElement; detail: HTMLElement; button: HTMLButtonElement } | undefined;
  let container: HTMLElement | undefined, titleSequence = 0;

  const say = (key: TextKey, values: (language: Language) => Record<string, string> = () => ({})) =>
    languages(page).map((language) => texts[language][key].replace(/\{(\w+)\}/gu, (_match, name: string) => values(language)[name] ?? "")).join(" / ");
  const set = (element: HTMLElement, text: string) => { if (element.textContent !== text) element.textContent = text; };

  const open = () => {
    const make = <K extends keyof HTMLElementTagNameMap>(tag: K, parent: HTMLElement) => parent.appendChild(page.createElement(tag));
    if (!container) {
      container = page.body.appendChild(page.createElement("div"));
      container.style.cssText = "position:fixed;inset-inline:0;bottom:1rem;z-index:2147483647;display:flex;flex-direction:column;gap:0.5rem;pointer-events:none";
    }
    const root = container.appendChild(page.createElement("section"));
    root.dataset.semio = "packed-load";
    root.style.cssText = "pointer-events:auto;margin-inline:auto;width:min(32rem,calc(100% - 2rem));box-sizing:border-box;padding:1rem;color-scheme:light dark;background:var(--semio-load-background,Canvas);color:var(--semio-load-foreground,CanvasText);border:1px solid var(--semio-load-border,CanvasText);border-radius:var(--semio-load-radius,0.5rem);font:var(--semio-load-font,1rem system-ui,sans-serif)";
    const title = make("strong", root), status = make("p", root), bar = make("progress", root), detail = make("p", root), button = make("button", root);
    title.id = `semio-packed-load-title-${++titleSequence}`;
    root.setAttribute("aria-labelledby", title.id);
    bar.setAttribute("aria-labelledby", title.id);
    bar.style.width = "100%";
    button.type = "button";
    button.style.font = "inherit";
    return { root, title, status, bar, detail, button };
  };

  const openDeferred = (id: string) => {
    const previousFocus = page.activeElement as HTMLElement | null, view = open();
    view.root.dataset.packedOperation = id;
    view.button.dataset.action = "retry";
    const cancel = view.root.appendChild(page.createElement("button"));
    cancel.type = "button";
    cancel.dataset.action = "cancel";
    cancel.style.font = "inherit";
    return { ...view, cancel, previousFocus };
  };

  const closeDeferred = (view: ReturnType<typeof openDeferred>) => {
    const focused = view.root.contains(page.activeElement);
    view.root.remove();
    if (focused && view.previousFocus?.isConnected) view.previousFocus.focus();
  };

  const renderDeferred = (state: { event: PackedDeferredLoadEvent; terminal: boolean; commandedAttempt: number | null; commandedAction?: "retry" | "cancel"; view?: ReturnType<typeof openDeferred> }) => {
    const event = state.event;
    if (event.stage === "failed") {
      const view = state.view ??= openDeferred(event.operationId);
      set(view.title, say("title"));
      view.status.setAttribute("role", "alert");
      set(view.status, say(event.code, () => ({ part: event.part ?? "" })));
      view.bar.hidden = view.detail.hidden = view.cancel.hidden = true;
      view.button.hidden = false;
      view.button.dataset.action = "dismiss";
      view.button.removeAttribute("aria-disabled");
      set(view.button, say("dismiss"));
      if (page.activeElement === view.cancel) view.button.focus();
      view.button.onclick = () => { closeDeferred(view); state.view = undefined; };
      return;
    }
    if (state.terminal) { if (state.view) closeDeferred(state.view); state.view = undefined; return; }
    const view = state.view ??= openDeferred(event.operationId), paused = event.stage === "paused", busy = state.commandedAttempt === event.attempt;
    const size = (bytes: number, language: Language) => new Intl.NumberFormat(language, { style: "unit", unit: "megabyte", maximumFractionDigits: 1 }).format(bytes / 1e6);
    set(view.title, say("title"));
    view.status.setAttribute("role", paused && !busy ? "alert" : "status");
    set(view.status, busy ? say("waiting") : paused ? say(event.code, () => ({ part: event.part ?? "" })) : say(event.stage as "loading" | "unpacking" | "preparing"));
    view.bar.hidden = view.detail.hidden = paused;
    view.bar.max = event.sizeBytes + event.totalBytes;
    if (event.stage === "preparing") view.bar.removeAttribute("value"); else view.bar.value = event.loadedBytes + event.unpackedBytes;
    set(view.detail, say("progress", language => ({ loaded: size(event.loadedBytes, language), total: size(event.totalBytes, language), unpacked: size(event.unpackedBytes, language), size: size(event.sizeBytes, language) })));
    if (!paused && page.activeElement === view.button) view.cancel.focus();
    view.button.hidden = !paused && !busy;
    view.button.dataset.action = busy ? "dismiss" : "retry";
    set(view.button, say(busy ? "dismiss" : "retry"));
    set(view.cancel, say("cancel"));
    view.button.setAttribute("aria-disabled", "false");
    view.cancel.setAttribute("aria-disabled", String(busy && state.commandedAction === "cancel"));
    const command = (action: PackedDeferredLoadCommand["action"]) => {
      if (state.terminal || action === "retry" && (state.event.stage !== "paused" || busy) || action === "cancel" && busy && state.commandedAction === "cancel") return;
      state.commandedAttempt = state.event.attempt;
      state.commandedAction = action;
      channel.postMessage({ kind: "deferred-load-command", operationId: state.event.operationId, attempt: state.event.attempt, action } satisfies PackedDeferredLoadCommand);
      renderDeferred(state);
    };
    view.button.onclick = busy ? () => { closeDeferred(view); state.view = undefined; } : () => command("retry");
    view.cancel.onclick = () => command("cancel");
  };

  const render = () => {
    const rows = [...files.values()];
    if (rows.every((row) => row.stage === "ready")) { notice?.root.remove(); notice = undefined; files.clear(); return; }
    notice ??= open();
    const { title, status, bar, detail, button } = notice;
    const stopped = rows.find((row) => row.stage === "failed") ?? rows.find((row) => row.stage === "cancelled");
    const stage = unfinished.find((name) => rows.some((row) => row.stage === name));
    const sum = (key: "loadedBytes" | "totalBytes" | "unpackedBytes" | "sizeBytes") => rows.reduce((total, row) => total + row[key], 0);
    const size = (bytes: number, language: Language) => new Intl.NumberFormat(language, { style: "unit", unit: "megabyte", maximumFractionDigits: 1 }).format(bytes / 1e6);
    set(title, say("title"));
    status.setAttribute("role", stopped ? "alert" : "status");
    set(status, stopped ? say(stopped.code!, () => ({ part: stopped.part ?? "" })) : say(stage!));
    bar.hidden = detail.hidden = stopped !== undefined;
    bar.max = sum("sizeBytes") + sum("totalBytes");
    if (stage === "preparing") bar.removeAttribute("value");
    else bar.value = sum("loadedBytes") + sum("unpackedBytes");
    set(detail, say("progress", (language) => ({ loaded: size(sum("loadedBytes"), language), total: size(sum("totalBytes"), language), unpacked: size(sum("unpackedBytes"), language), size: size(sum("sizeBytes"), language) })));
    set(button, say(stopped ? "retry" : "cancel"));
    button.onclick = stopped ? reload : () => channel.postMessage({ kind: "cancel" });
  };

  channel.onmessage = (event: MessageEvent<unknown>) => {
    if (isPackedDeferredLoadEvent(event.data)) {
      const next = event.data, current = operations.get(next.operationId);
      if (current && (current.terminal || next.attempt < current.event.attempt || next.attempt === current.event.attempt && next.revision <= current.event.revision)) return;
      const state = current ?? { event: next, terminal: false, commandedAttempt: null };
      state.event = next;
      state.terminal = next.stage === "ready" || next.stage === "cancelled" || next.stage === "failed";
      operations.set(next.operationId, state);
      renderDeferred(state);
      return;
    }
    const data = event.data as PackedLoadEvent;
    if (data?.kind !== "load") return;
    files.set(data.file, data);
    render();
  };
  const stop = () => { channel.close(); for (const state of operations.values()) if (state.view) closeDeferred(state.view); operations.clear(); container?.remove(); watched.delete(page); };
  watched.set(page, stop);
  return stop;
}

export type BrowserSupportV1 = "full" | "unsaved" | "none";

/** 🩺️ Asks by feature, loading nothing, whether this browser runs the editors (`none`: no), and whether it also keeps documents (`unsaved`: no).
 * Self-contained on purpose: static pages embed this function's source. */
export function browserSupportV1(view: Window & typeof globalThis): BrowserSupportV1 {
  var wasm = view.WebAssembly as unknown as { Suspending?: unknown; promising?: unknown; compileStreaming?: unknown } | undefined, moduleWorkers = false;
  try {
    new view.Worker("data:text/javascript,", { get type() { moduleWorkers = true; return "module" as const; } }).terminate();
  } catch (error) {
    void error;
  }
  if (!moduleWorkers || !wasm || typeof wasm.Suspending !== "function" || typeof wasm.promising !== "function" || typeof wasm.compileStreaming !== "function" || typeof view.DecompressionStream !== "function") return "none";
  try {
    if (view.indexedDB && view.navigator.locks) return "full";
  } catch (error) {
    void error;
  }
  return "unsaved";
}

/** 🚧️ Says in the reader's language, else in every one, that this browser cannot run the editors; answers whether it cannot.
 * Self-contained on purpose: a page embeds this function's source as a classic script, so it speaks even where no module loads. */
export function showUnsupportedBrowserV1(view: Window & typeof globalThis, messages: Readonly<Record<string, string>>, support: BrowserSupportV1): boolean {
  if (support !== "none") return false;
  view.document.documentElement.setAttribute("data-semio-browser-support", "none");
  function show() {
    var page = view.document;
    if (page.querySelector("[data-semio=unsupported-browser]")) return;
    var preferred = view.navigator.languages || [view.navigator.language], chosen = Object.keys(messages);
    for (var index = 0; index < preferred.length; index++) {
      var language = String(preferred[index]).slice(0, 2).toLowerCase();
      if (messages[language]) { chosen = [language]; break; }
    }
    var root = page.body.appendChild(page.createElement("section"));
    root.setAttribute("data-semio", "unsupported-browser");
    root.setAttribute("role", "alert");
    root.style.cssText = "visibility:visible;position:fixed;top:1rem;left:0;right:0;margin:0 auto;max-width:32rem;padding:1rem;z-index:2147483647;background:#fff;color:#000;border:2px solid #000;font:1rem system-ui,sans-serif";
    for (var each = 0; each < chosen.length; each++) {
      var line = root.appendChild(page.createElement("p"));
      line.setAttribute("lang", chosen[each]!);
      line.textContent = messages[chosen[each]!]!;
    }
  }
  if (view.document.body) show(); else view.document.addEventListener("DOMContentLoaded", show);
  return true;
}

export const UNSUPPORTED_BROWSER_TEXTS_V1: Readonly<Record<Language, string>> = { en: texts.en.unsupported, de: texts.de.unsupported };

/** 📜️ The classic script a static page runs before its program. */
export const unsupportedBrowserScriptV1 = (): string => `(${showUnsupportedBrowserV1.toString()})(window,${JSON.stringify(UNSUPPORTED_BROWSER_TEXTS_V1).replace(/</gu, "\\u003c")},(${browserSupportV1.toString()})(window));`;
