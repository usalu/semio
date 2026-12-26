/** 🔬️ Every React commit of one undo in the house: what set state (component and hook), what arrived from the program just before, how many components rendered,
 * when it happened; grouped by trigger. Needs an unminified build for names. usage: commit-trace-run.mjs <url> */
import { writeFileSync } from "node:fs";
import { chromium } from "/Users/ueli/Documents/semio/node_modules/playwright/index.mjs";

const url = process.argv[2], sleep = ms => new Promise(r => setTimeout(r, ms));
const browser = await chromium.launch({ channel: "chrome", headless: true, args: ["--use-angle=metal", "--enable-gpu", "--ignore-gpu-blocklist"] });
const page = await browser.newPage({ viewport: { width: 1400, height: 900 } });
await page.addInitScript(() => {
  window.__trace = null;
  let lastMessage = "";
  const Real = window.Worker;
  window.Worker = class extends Real { constructor(...a) { super(...a); this.addEventListener("message", e => { const d = e.data ?? {}; lastMessage = `${d.kind ?? d.type ?? "?"}${d.effects ? "+effects" : ""}${d.uiPatches?.length ? "+patches" : ""}`; if (window.__trace) window.__trace.messages.push([Math.round(performance.now() - window.__trace.t0), lastMessage]); }); } };
  const name = f => { const t = f.type; return t ? t.displayName || t.name || (t.render && (t.render.displayName || t.render.name)) || "anonymous" : String(f.tag); };
  const shapeOf = v => { try { if (v instanceof Map) return `Map(${[...v.keys()].slice(0, 2).join()})`; if (v instanceof Set) return "Set"; if (Array.isArray(v)) return `[${v.length}]`; if (v && typeof v === "object") return `{${Object.keys(v).slice(0, 5).join(",")}}`; return String(v).slice(0, 30); } catch { return "?"; } };
  /** Which hooks or context made this component run although its parent did not. */
  const why = f => {
    const a = f.alternate; if (!a) return "mount";
    const changed = []; let i = 0, x = f.memoizedState, y = a.memoizedState;
    for (; x && y; x = x.next, y = y.next, i++) if (x.queue && x.memoizedState !== y.memoizedState) changed.push(`state#${i}=${shapeOf(x.memoizedState)}`);
    for (let d = f.dependencies?.firstContext; d; d = d.next) if (d.memoizedValue !== undefined && a.dependencies) { for (let e = a.dependencies.firstContext; e; e = e.next) if (e.context === d.context && e.memoizedValue !== d.memoizedValue) changed.push(`context ${d.context.displayName ?? Object.keys(d.memoizedValue ?? {}).slice(0, 4).join("/")}`); }
    if (f.memoizedProps !== a.memoizedProps) changed.push("props");
    return changed.join(", ") || "external store";
  };
  window.__REACT_DEVTOOLS_GLOBAL_HOOK__ = { supportsFiber: true, renderers: new Map(), inject() { return 1; }, onScheduleFiberRoot() {}, onCommitFiberUnmount() {}, onPostCommitFiberRoot() {}, checkDCE() {}, onCommitFiberRoot(_, root) {
    const trace = window.__trace; if (!trace) return;
    let rendered = 0; const starts = [];
    const walk = (f, parentRan) => { for (; f; f = f.sibling) {
      const component = f.tag === 0 || f.tag === 11 || f.tag === 15 || f.tag === 1;
      const ran = component && (f.flags & 1) && (!f.alternate || f.memoizedProps !== f.alternate.memoizedProps || f.memoizedState !== f.alternate.memoizedState || f.dependencies !== null);
      if (ran) { rendered++; if (!parentRan && f.alternate) starts.push(`${name(f)} [${why(f)}]`); }
      if (!f.alternate || f.child !== f.alternate.child) walk(f.child, parentRan || ran);
    } };
    walk(root.current, false);
    trace.commits.push({ tree: root.containerInfo instanceof Node ? "page" : "3d", at: Math.round(performance.now() - trace.t0), rendered, starts: [...new Set(starts)].slice(0, 6), after: lastMessage });
  } };
});
await page.goto(url);
await page.waitForSelector("#cad-play-shape .semio-world-3d-host[data-instances-json]", { timeout: 200000 }); await sleep(7000);
const count = () => page.evaluate(() => JSON.parse(document.querySelector("#cad-play-shape .semio-world-3d-host").dataset.instancesJson).length);
await page.mouse.click(680, 250); await sleep(500);
await page.keyboard.press("Shift+B"); await sleep(400); for (const [x, y] of [[95, 320], [150, 342], [150, 280]]) { await page.mouse.click(x, y); await sleep(300); }
await sleep(5000);
const n = await count();
await page.evaluate(() => { window.__trace = { t0: performance.now(), commits: [], messages: [] }; window.__first = null; const watch = () => { const list = JSON.parse(document.querySelector("#cad-play-shape .semio-world-3d-host").dataset.instancesJson); if (window.__first === null && list.length !== window.__n) window.__first = Math.round(performance.now() - window.__trace.t0); else requestAnimationFrame(watch); }; window.__n = JSON.parse(document.querySelector("#cad-play-shape .semio-world-3d-host").dataset.instancesJson).length; requestAnimationFrame(watch); window.__trace.t0 = performance.now(); });
await page.keyboard.press("Meta+z");
await sleep(3000);
const trace = await page.evaluate(() => ({ ...window.__trace, first: window.__first }));
writeFileSync(new URL("./commit-trace.json", import.meta.url), JSON.stringify(trace, null, 1));
console.log(`page tree: ${trace.commits.filter(c => c.tree === "page").length} commits, ${trace.commits.filter(c => c.tree === "page").reduce((s, c) => s + c.rendered, 0)} renders; 3d trees: ${trace.commits.filter(c => c.tree === "3d").length} commits, ${trace.commits.filter(c => c.tree === "3d").reduce((s, c) => s + c.rendered, 0)} renders`);
console.log(`objects ${n} → ${await count()}; ${trace.commits.length} commits, ${trace.commits.reduce((s, c) => s + c.rendered, 0)} renders, ${trace.messages.length} worker messages, first changed picture ${trace.first} ms after the key, last commit at ${trace.commits.at(-1)?.at} ms`);
const groups = new Map();
for (const c of trace.commits) { const key = `${c.tree}: ${c.starts.join(" + ") || "(mounts only)"}`; const g = groups.get(key) ?? { n: 0, rendered: 0, after: new Set() }; g.n++; g.rendered += c.rendered; g.after.add(c.after); groups.set(key, g); }
for (const [key, g] of [...groups].sort((a, b) => b[1].rendered - a[1].rendered).slice(0, 16)) console.log(`${String(g.n).padStart(3)}×  ${String(g.rendered).padStart(5)} renders  after ${[...g.after].slice(0, 3).join(",")}  ::  ${key.slice(0, 260)}`);
await browser.close();
