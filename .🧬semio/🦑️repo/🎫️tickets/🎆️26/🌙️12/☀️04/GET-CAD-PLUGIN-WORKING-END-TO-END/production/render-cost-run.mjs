/** ⏱️ What the page does per undo step and per change of the active window: React commits, components rendered again and main-thread time, in the house and in the
 * saved 500-object document. usage: render-cost-run.mjs <url> [pairs] */
import { execFileSync } from "node:child_process";
import { rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { chromium } from "/Users/ueli/Documents/semio/node_modules/playwright/index.mjs";

const [url, pairs = "10"] = process.argv.slice(2), server = new URL(url).host, sleep = ms => new Promise(r => setTimeout(r, ms));
const shape = "#cad-play-shape .semio-world-3d-host", flags = ["--use-angle=metal", "--enable-gpu", "--ignore-gpu-blocklist"];
for (const name of ["house", "500 objects"]) {
  const dir = `${tmpdir()}/render-${new URL(url).port}`;
  rmSync(dir, { recursive: true, force: true });
  const long = name !== "house";
  if (long) {
    execFileSync("cp", ["-cR", `${process.env.HOME}/.sbc/saved-sessions/edits500-fails`, dir]);
    for (const gone of ["Default/Cache", "Default/Code Cache", "SingletonLock", "SingletonCookie", "SingletonSocket"]) rmSync(`${dir}/${gone}`, { recursive: true, force: true });
  }
  const context = await chromium.launchPersistentContext(dir, { channel: "chrome", headless: true, viewport: { width: 1400, height: 900 }, args: [...flags, ...(long ? [`--host-resolver-rules=MAP 127.0.0.1:8793 ${server}`] : [])] });
  const page = await context.newPage();
  /* React tells a devtools hook of every commit, in a production build too; a fiber that ran again carries the PerformedWork flag */
  await page.addInitScript(() => {
    window.__cost = { commits: 0, rendered: 0 };
    const walk = fiber => { for (; fiber; fiber = fiber.sibling) { if ((fiber.tag === 0 || fiber.tag === 11 || fiber.tag === 15) && (fiber.flags & 1) && fiber.alternate) window.__cost.rendered++; if (!fiber.alternate || fiber.child !== fiber.alternate.child) walk(fiber.child); } };
    window.__REACT_DEVTOOLS_GLOBAL_HOOK__ = { supportsFiber: true, renderers: new Map(), inject() { return 1; }, onScheduleFiberRoot() {}, onCommitFiberUnmount() {}, onPostCommitFiberRoot() {}, checkDCE() {}, onCommitFiberRoot(_, root) { window.__cost.commits++; walk(root.current); } };
  });
  await page.goto(long ? "http://127.0.0.1:8793/" : url);
  const count = () => page.evaluate(sel => JSON.parse(document.querySelector(sel)?.dataset.instancesJson ?? "[]").length, shape).catch(() => 0);
  for (let t = Date.now(); Date.now() - t < 240000 && await count() < (long ? 500 : 15); ) await sleep(500);
  await sleep(6000);
  const cdp = await context.newCDPSession(page);
  await cdp.send("Performance.enable");
  const metrics = async () => Object.fromEntries((await cdp.send("Performance.getMetrics")).metrics.map(m => [m.name, m.value]));
  const cost = () => page.evaluate(() => ({ ...window.__cost }));
  const measure = async (times, act) => {
    const a = await metrics(), c = await cost();
    for (let k = 0; k < times; k++) await act(k);
    const b = await metrics(), d = await cost();
    return `${((d.commits - c.commits) / times).toFixed(1)} commits, ${((d.rendered - c.rendered) / times).toFixed(0)} components rendered again, ${(((b.TaskDuration - a.TaskDuration) * 1000) / times).toFixed(0)} ms main thread`;
  };
  await page.mouse.click(680, 250); await sleep(500);
  const box = async () => { const n = await count(); await page.keyboard.press("Shift+B"); await sleep(400); for (const [x, y] of [[95, 320], [150, 342], [150, 280]]) { await page.mouse.click(x, y); await sleep(300); } for (let t = Date.now(); Date.now() - t < 15000 && await count() !== n + 1; ) await sleep(100); };
  await box(); await sleep(3000);
  const n = await count();
  const step = async (chord, to) => { await page.keyboard.press(chord); for (let t = Date.now(); Date.now() - t < 20000 && await count() !== to; ) await sleep(50); await sleep(1500); };
  console.log(`${name} (${n} objects), per undo/redo step: ${await measure(Number(pairs) * 2, k => step(k % 2 ? "Meta+Shift+z" : "Meta+z", k % 2 ? n : n - 1))}`);
  console.log(`${name}, per change of the active window: ${await measure(20, async k => { await page.mouse.click(k % 2 ? 680 : 1380, 250); await sleep(900); })}`);
  await context.close(); rmSync(dir, { recursive: true, force: true });
}
