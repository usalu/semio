/** 🩺️ Asks by feature, loading nothing, whether this browser runs the editor (`none`: no) and whether it also keeps drawings (`unsaved`: no). The release step prefixes this to the page boot. */
export function browserSupportV1(view) {
  const wasm = view.WebAssembly;
  let moduleWorkers = false;
  try {
    new view.Worker("data:text/javascript,", { get type() { moduleWorkers = true; return "module"; } }).terminate();
  } catch {}
  if (!moduleWorkers || typeof wasm?.Suspending !== "function" || typeof wasm.promising !== "function" || typeof wasm.compileStreaming !== "function" || typeof view.DecompressionStream !== "function") return "none";
  try {
    if (view.indexedDB && view.navigator.locks && view.localStorage) return "full";
  } catch {}
  return "unsaved";
}

/** 🚦️ Whether the program is on the page, so the boot panel's starting line can go: a surface canvas, a start the program itself gave up on, or a mounted shell with nothing left busy. */
export function programStartedV1(page) {
  if (page.querySelector("[data-surface-role] canvas, [data-plugin-start-failed]")) return true;
  return !!page.querySelector("#root > *") && !page.querySelector('[aria-busy="true"]');
}
/** 📱️ Keeps the preview controls touch-sized and clear of the active mobile panel. */
export const PREVIEW_CHROME_STYLE_V1 = `
body:has([data-panel="mobilePanel"][data-panel-visible="true"]) [data-semio-preview] { visibility: hidden !important; }
@media (max-width: 699px) {
  [data-semio-preview] button { min-width: 44px; min-height: 44px; }
}
`;

