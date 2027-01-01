/** 🩺️ Asks by feature, loading nothing, whether this browser runs the editor (`none`: no) and whether it also keeps drawings (`unsaved`: no). The release step prefixes this to the page boot. */
export function browserSupportV1(view) {
  const wasm = view.WebAssembly;
  if (typeof wasm?.Suspending !== "function" || typeof wasm.promising !== "function" || typeof wasm.compileStreaming !== "function" || typeof view.DecompressionStream !== "function") return "none";
  let moduleWorkers = false;
  try {
    new view.DecompressionStream("gzip");
    new view.Worker("data:text/javascript,", { get type() { moduleWorkers = true; return "module"; } }).terminate();
  } catch {
    return "none";
  }
  if (!moduleWorkers) return "none";
  return browserCanKeepV1(view) ? "full" : "unsaved";
}

/** 🗃️ Checks whether the browser provides the drawing store and its ownership APIs. */
export function browserCanKeepV1(view) {
  try {
    return !!(view.indexedDB && view.navigator.locks && view.localStorage);
  } catch {
    return false;
  }
}

/** 🚦️ Whether the program is on the page, so the boot panel's starting line can go: a surface canvas, a start the program itself gave up on, or a mounted shell with nothing left busy. */
export function programStartedV1(page) {
  if (page.querySelector("[data-surface-role] canvas, [data-plugin-start-failed]")) return true;
  return !!page.querySelector("#root > *") && !page.querySelector('[aria-busy="true"]');
}
/** 🚧️ The boxes a floating notice must not lie over: the shell's bars and panels, every window's own chips and on-surface
 * controls, the view gizmo and, where the page draws, every window that only holds controls or text, and the middle of the drawing. */
export function noticeObstaclesV1(page) {
  const shown = nodes => [...nodes].map(node => node.getBoundingClientRect()).filter(box => box.width && box.height);
  const taken = shown(page.querySelectorAll('[data-slot="panel"], [data-slot="utility-bar-overlay"], [data-slot="navbar"], [data-slot="footer"], [data-window-frame-chip], [data-surface-control], [data-gesture-bar]'));
  const surfaces = [...page.querySelectorAll("[data-drawing-surface]")];
  if (!surfaces.length) return taken;
  taken.push(...shown([...page.querySelectorAll('[data-slot="window-body"]')].filter(body => !body.querySelector("[data-drawing-surface]"))));
  for (const box of shown(surfaces)) {
    const x = box.left + box.width / 2, y = box.top + box.height / 2;
    taken.push({ left: x, right: x + 1, top: y, bottom: y + 1 });
  }
  for (const box of shown(page.querySelectorAll("[data-orbit-view-gizmo]"))) taken.push({ left: box.right - 96, right: box.right, top: box.bottom - 128, bottom: box.bottom });
  return taken;
}

/** 📱️ Keeps the preview controls touch-sized and clear of the active mobile panel. */
export const PREVIEW_CHROME_STYLE_V1 = `
body:has([data-panel="mobilePanel"][data-panel-visible="true"]) [data-semio-preview] { visibility: hidden !important; }
@media (max-width: 699px) {
  [data-semio-preview] button { min-width: 44px; min-height: 44px; }
}
`;

