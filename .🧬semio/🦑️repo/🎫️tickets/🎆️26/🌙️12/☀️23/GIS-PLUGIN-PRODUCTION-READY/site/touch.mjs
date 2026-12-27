/** 📱️ Uses the site like a phone: 390 x 844 at triple density, touch input only, a slowed processor. Taps, pans, pinches and long-presses, checks gesture rendering, document framing and touch target size, and takes pictures. Usage: node touch.mjs <origin> <map|terrain> <output folder> [<slowdown>] */
import { launchChromium } from "./tests/browser.mjs";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
const [origin, page, out, slowdown = "4"] = process.argv.slice(2);
mkdirSync(out, { recursive: true });
const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms)), home = mkdtempSync(join(out, "browser-"));
let context;
try {
  const browser = await launchChromium(home);
  context = browser.context;
  const session = browser.session;
  let pictures = 0;
  session.on("Runtime.exceptionThrown", ({ exceptionDetails }) => console.log("uncaught", exceptionDetails.exception?.description?.slice(0, 200)));
  const send = (method, params = {}) => session.send(method, params);
  const run = async (expression) => (await send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true }))?.result?.value;
  const capture = async (params) => (await send("Page.captureScreenshot", params)).data;
  const picture = async (name) => writeFileSync(join(out, `${String(++pictures).padStart(2, "0")}-${page}-${name}.jpg`), Buffer.from(await capture({ format: "jpeg", quality: 55 }), "base64"));
  const gestureFrame = () => capture({ format: "png", clip: { x: 120, y: 350, width: 200, height: 250, scale: 0.25 } });
  const changedPixels = (before, after) => run(`(async () => {
    const decode = async (base64) => createImageBitmap(new Blob([Uint8Array.from(atob(base64), (byte) => byte.charCodeAt(0))], { type: "image/png" }));
    const [first, second] = await Promise.all([${JSON.stringify(before)}, ${JSON.stringify(after)}].map(decode));
    const canvas = new OffscreenCanvas(first.width, first.height);
    const context = canvas.getContext("2d", { willReadFrequently: true });
    const pixels = (image) => {
      context.drawImage(image, 0, 0);
      return context.getImageData(0, 0, first.width, first.height).data;
    };
    const a = pixels(first), b = pixels(second);
    let count = 0;
    for (let i = 0; i < a.length; i += 4) {
      if (Math.max(Math.abs(a[i] - b[i]), Math.abs(a[i + 1] - b[i + 1]), Math.abs(a[i + 2] - b[i + 2])) >= 16) count++;
    }
    return count / (a.length / 4);
  })()`);
  const assertFraming = async () => {
    const framing = await run("({ scale: visualViewport.scale, x: scrollX, y: scrollY, width: innerWidth, contentWidth: document.documentElement.scrollWidth })");
    if (!framing || framing.scale !== 1 || framing.x !== 0 || framing.y !== 0 || framing.width !== framing.contentWidth) {
      throw new Error(`The mobile gesture moved or overflowed the document: ${JSON.stringify(framing)}`);
    }
  };
  const touch = (type, points) => send("Input.dispatchTouchEvent", { type, touchPoints: points.map(([x, y], id) => ({ x, y, id })) });
  const tap = async (x, y, hold = 60) => { await touch("touchStart", [[x, y]]); await wait(hold); await touch("touchEnd", []); await wait(700); };
  const move = async (from, to, steps = 12) => { await touch("touchStart", from); for (let step = 1; step <= steps; step++) { await touch("touchMove", from.map(([x, y], index) => [x + ((to[index][0] - x) * step) / steps, y + ((to[index][1] - y) * step) / steps])); await wait(16); } await touch("touchEnd", []); await wait(1500); };
  const place = (pattern) => run(`(() => { const all = [...document.querySelectorAll('button,[role=button],[role^=menuitem],[role=option],a')].filter((e) => e.offsetParent && ${pattern}.test(((e.getAttribute('aria-label') || '') + ' ' + e.textContent).trim())); const r = all[0]?.getBoundingClientRect(); return r ? [r.x + r.width / 2, r.y + r.height / 2, r.width, r.height] : null; })()`);
  const press = async (pattern) => { const at = await place(pattern); if (at) await tap(at[0], at[1]); return at; };
  const look = () => run(`(document.querySelector('[data-slot="map-scale"],[data-map-scale]')?.textContent ?? [...document.querySelectorAll('div')].map((e) => e.childElementCount ? '' : e.textContent.trim()).find((t) => /^[\\d.,]+ (km|m)$/.test(t)) ?? '') + ' zoom ' + visualViewport.scale + ' scroll ' + scrollX + ',' + scrollY`);
  await send("Page.enable"); await send("Runtime.enable");
  await send("Emulation.setDeviceMetricsOverride", { width: 390, height: 844, deviceScaleFactor: 3, mobile: true });
  await send("Emulation.setTouchEmulationEnabled", { enabled: true, maxTouchPoints: 5 });
  if (Number(slowdown) > 1) await send("Emulation.setCPUThrottlingRate", { rate: Number(slowdown) });
  const start = Date.now();
  await send("Page.navigate", { url: `${origin}/${page}/` });
  for (let quiet = 0; quiet < 3 && Date.now() - start < 90000; ) { await wait(500); quiet = (await run("!/Loading semio|Opening|Rebuilding/.test(document.body.innerText) && !!document.querySelector('canvas')")) ? quiet + 1 : 0; }
  if (!(await run("!!document.querySelector('canvas') && !/The editor stopped|Loading semio/.test(document.body.innerText)"))) {
    throw new Error("The GIS canvas did not become ready");
  }
  console.log("ready after", Date.now() - start, "ms"); await wait(3000); await picture("start");
  const dockTargets = await run(`[...document.querySelectorAll('[data-slot="mode-dock-tab"] [role="tab"],[data-slot="mode-dock-tab-close"]')]
    .filter((node) => node.offsetParent)
    .map((node) => { const { width, height } = node.getBoundingClientRect(); return [width, height]; })`);
  if (!dockTargets?.length || dockTargets.some(([width, height]) => Math.round(width) < 44 || Math.round(height) < 44)) {
    throw new Error(`The mobile dock has undersized controls: ${JSON.stringify(dockTargets)}`);
  }
  console.log("mobile dock targets", JSON.stringify(dockTargets));
  console.log("start  ", await look());
  await assertFraming();
  let frame = await gestureFrame();
  let idleChange;
  for (let attempt = 0; attempt < 5; attempt++) {
    const before = frame;
    await wait(1000);
    frame = await gestureFrame();
    idleChange = await changedPixels(before, frame);
    if (Number.isFinite(idleChange) && idleChange < 0.05) break;
  }
  if (!Number.isFinite(idleChange) || idleChange >= 0.05) throw new Error(`The canvas did not settle before testing touch motion: ${idleChange}`);
  const assertGesture = async (name, from, to) => {
    const before = frame;
    await move(from, to);
    await assertFraming();
    frame = await gestureFrame();
    const change = await changedPixels(before, frame);
    if (!Number.isFinite(change) || change < Math.max(0.05, idleChange * 2)) {
      throw new Error(`The canvas did not visibly respond to the ${name} gesture: ${change}`);
    }
    console.log(name, await look(), "changed canvas fraction", change);
    await picture(name);
  };
  await assertGesture("pan", [[200, 520]], [[90, 420]]);
  await assertGesture("pinch", [[170, 480], [230, 540]], [[80, 390], [320, 630]]);
  await tap(200, 480, 900); await picture("long-press"); await send("Input.dispatchKeyEvent", { type: "keyDown", key: "Escape", code: "Escape" }); await wait(500);
  console.log("menu   ", JSON.stringify(await press("/^Menu/"))); await picture("menu"); await press("/^Menu/");
  console.log("actions", JSON.stringify(await press("/^Actions/"))); await picture("actions"); await press("/^Actions/");
  console.log("tools  ", JSON.stringify(await press("/^Utilities/"))); await picture("utilities");
  console.log("small targets", await run("JSON.stringify([...document.querySelectorAll('button,[role=button],a')].filter((e) => e.offsetParent).map((e) => [((e.getAttribute('aria-label') || e.textContent).trim()).slice(0, 40), Math.round(e.getBoundingClientRect().width), Math.round(e.getBoundingClientRect().height)]).filter(([, w, h]) => w > 0 && (w < 24 || h < 24)))"));
  console.log("overflow", await run("document.documentElement.scrollWidth + ' of ' + innerWidth"));
  const rss = await send("Performance.enable").then(() => send("Performance.getMetrics")); console.log("page heap MB", Math.round((rss.metrics.find((one) => one.name === "JSHeapUsedSize")?.value ?? 0) / 1e6));
} finally { await context?.close(); rmSync(home, { recursive: true, force: true }); }
process.exit(0);
