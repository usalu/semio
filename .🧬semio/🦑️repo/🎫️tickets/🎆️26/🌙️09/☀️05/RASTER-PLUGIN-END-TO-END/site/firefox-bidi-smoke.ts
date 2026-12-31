import sharp from "sharp";
import { spawn } from "node:child_process";
import { mkdtemp, mkdir, rm, readFile } from "node:fs/promises";
import { createServer } from "node:net";
import { join, resolve } from "node:path";
import { serveStaticSite } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";

const [folder, ...options] = process.argv.slice(2);
if (!folder || options.some(option => option !== "--quick" && option !== "--drawing") || options.length > 1) {
  throw Error("Usage: firefox-bidi-smoke.ts <packed-site> [--quick|--drawing]");
}
const quick = options.includes("--quick");
const drawing = options.includes("--drawing");
const generated = resolve(import.meta.dir, "../🗑️generated");
await mkdir(generated, { recursive: true });
const profile = await mkdtemp(join(generated, "firefox-bidi-"));
const reservation = createServer();
await new Promise<void>((ok, fail) => reservation.once("error", fail).listen(0, "127.0.0.1", ok));
const port = (reservation.address() as { port: number }).port;
await new Promise<void>(ok => reservation.close(() => ok()));
const { server, origin } = await serveStaticSite(resolve(folder));
const defaultFirefox = process.platform === "darwin" ? "/Applications/Firefox.app/Contents/MacOS/firefox"
  : process.platform === "win32" ? join(process.env.ProgramFiles ?? "C:\\Program Files", "Mozilla Firefox", "firefox.exe")
    : "firefox";
const browser = spawn(process.env.RASTER_STOCK_FIREFOX ?? defaultFirefox, ["--headless", "--no-remote", "--profile", profile, "--remote-debugging-port", String(port)], { stdio: ["ignore", "ignore", "pipe"] });
let stderr = "";
let startupError: Error | undefined;
browser.once("error", error => { startupError = error; });
browser.stderr.on("data", chunk => { stderr = (stderr + chunk).slice(-4000); });
let socket: WebSocket | undefined;
try {
  const deadline = Date.now() + 30_000;
  while (Date.now() < deadline) {
    if (startupError) throw startupError;
    if (browser.exitCode !== null) throw Error(`Firefox exited ${browser.exitCode}: ${stderr}`);
    try {
      socket = await new Promise<WebSocket>((ok, fail) => {
        const ws = new WebSocket(`ws://127.0.0.1:${port}/session`);
        const timer = setTimeout(() => { ws.close(); fail(Error("connect timeout")); }, 1000);
        ws.onopen = () => { clearTimeout(timer); ok(ws); };
        ws.onerror = () => { clearTimeout(timer); fail(Error("not ready")); };
      });
      break;
    } catch { await new Promise(ok => setTimeout(ok, 250)); }
  }
  if (!socket) throw Error(`Firefox BiDi unavailable: ${stderr}`);
  let id = 0;
  const pending = new Map<number, { resolve: (value: any) => void; reject: (error: Error) => void }>();
  socket.onmessage = event => {
    const message = JSON.parse(String(event.data));
    const entry = pending.get(message.id);
    if (!entry) return;
    pending.delete(message.id);
    message.type === "error" ? entry.reject(Error(JSON.stringify(message))) : entry.resolve(message.result);
  };
  const command = (method: string, params: object = {}) => new Promise<any>((resolve, reject) => {
    const sequence = ++id;
    const timer = setTimeout(() => { pending.delete(sequence); reject(Error(`${method} timed out`)); }, 200_000);
    pending.set(sequence, { resolve: value => { clearTimeout(timer); resolve(value); }, reject: error => { clearTimeout(timer); reject(error); } });
    socket!.send(JSON.stringify({ id: sequence, method, params }));
  });
  const { capabilities } = await command("session.new", { capabilities: {} });
  console.log("Firefox WebDriver session", JSON.stringify({
    browser: capabilities.browserName, version: capabilities.browserVersion, platform: capabilities.platformName,
  }));
  const harness = await readFile(join(import.meta.dir, "acceptance-harness.js"), "utf8");
  await command("script.addPreloadScript", { functionDeclaration: `() => { ${harness} }` });
  const { context } = await command("browsingContext.create", { type: "tab" });
  if (drawing) {
    await command("browsingContext.setViewport", { context, viewport: { width: 1600, height: 1050 }, devicePixelRatio: 1 });
  }
  await command("browsingContext.navigate", { context, url: origin, wait: "complete" });
  const until = Date.now() + 180_000;
  let booted = false;
  while (Date.now() < until) {
    const result = await command("script.evaluate", { target: { context }, awaitPromise: false, expression: `JSON.stringify({error:document.querySelector('[data-semio-os-error]')?.getAttribute('data-semio-os-error')??null,ready:!!document.querySelector('[data-semio-os-ready]'),canvas:[...document.querySelectorAll('[data-surface-id$=":raster-composite"] canvas')].some(x=>x.getBoundingClientRect().width>0&&x.getBoundingClientRect().height>0)})` });
    if (result.type !== "success") throw Error(JSON.stringify(result));
    const state = JSON.parse(result.result.value);
    if (state.error !== null) throw Error(`Shell error: ${state.error}`);
    if (state.ready && state.canvas) { booted = true; console.log("Passed Firefox BiDi: shell ready and raster canvas rendered"); break; }
    if (Date.now() + 1000 >= until) throw Error(`Editor did not render: ${JSON.stringify(state)}`);
    await new Promise(ok => setTimeout(ok, 1000));
  }
  if (!booted) throw Error("Editor did not render before the deadline");
  const evaluate = async (expression: string) => {
    const reply = await command("script.evaluate", { target: { context }, awaitPromise: true, expression });
    if (reply.type !== "success") throw Error(JSON.stringify(reply));
    return reply.result.value;
  };
  await evaluate(`(async()=>{for(let i=0;i<120;i++){const veil=document.querySelector('[data-slot="introduction-veil"]');if(!veil)return true;const skip=[...veil.querySelectorAll('button')].find(x=>/skip|überspringen/i.test(x.textContent));if(skip)skip.click();else document.dispatchEvent(new KeyboardEvent("keydown",{key:"Escape",bubbles:true}));await new Promise(r=>setTimeout(r,500));}throw Error("Introduction did not close")})()`);
  console.log("Firefox page", await evaluate(`JSON.stringify({lang:document.documentElement.lang,menus:[...document.querySelectorAll('[role=menubar] button')].map(e=>e.textContent),veil:!!document.querySelector('[data-slot="introduction-veil"]')})`));
  const prior = await evaluate(`JSON.stringify([...document.querySelectorAll('[data-surface-id$=":raster-composite"]')].flatMap(e=>JSON.parse(e.getAttribute("data-layers-json")||"[]").map(x=>x.imageKey).filter(Boolean)))`);
  const click = async (selector: string, label: string) => {
    const point = JSON.parse(await evaluate(`(()=>{const e=[...document.querySelectorAll(${JSON.stringify(selector)})].find(e=>e.textContent.includes(${JSON.stringify(label)})&&e.getClientRects().length);if(!e)throw Error("Missing control "+${JSON.stringify(label)});const r=e.getBoundingClientRect();return JSON.stringify({x:Math.round(r.x+r.width/2),y:Math.round(r.y+r.height/2)});})()`));
    await command("input.performActions", { context, actions: [{type:"pointer",id:"mouse",parameters:{pointerType:"mouse"},actions:[{type:"pointerMove",x:point.x,y:point.y},{type:"pointerDown",button:0},{type:"pointerUp",button:0}]}] });
  };
  if (quick) {
    const before = JSON.parse(await evaluate(`JSON.stringify(JSON.parse(document.querySelector('[data-surface-id$=":raster-composite"]')?.getAttribute("data-layers-json") || "[]").map(row => row.id))`));
    await click('[role=menubar] button', 'Actions');
    const found = await evaluate(`window.__h.until(()=>[...document.querySelectorAll('[role=menu] [role^=menuitem]')].some(e=>e.textContent.includes('Add Layer')&&e.getClientRects().length),15000)`);
    if (!found) throw Error("Add Layer menu action missing");
    await click('[role=menu] [role^=menuitem]', 'Add Layer');
    const executable = await evaluate(`window.__h.until(()=>[...document.querySelectorAll('button')].some(e=>e.textContent.trim()==='Execute'&&e.getClientRects().length&&!e.disabled&&e.getAttribute('aria-disabled')!=='true'),15000)`);
    if (!executable) throw Error("Add Layer execution control missing");
    await click('button:not(:disabled):not([aria-disabled=true])', 'Execute');
    const changed = await evaluate(`window.__h.until(()=>{const before=${JSON.stringify(before)};const rows=JSON.parse(document.querySelector('[data-surface-id$=":raster-composite"]')?.getAttribute("data-layers-json")||"[]");return rows.length===before.length+1&&rows.filter(row=>!before.includes(row.id)).length===1},180000)`);
    if (!changed) throw Error("Add Layer did not publish a new Raster layer");
    console.log("Passed Firefox BiDi: Raster Add Layer published one new layer");
  } else {
  await click('[role=menubar] button', 'File');
  await evaluate(`window.__h.until(()=>[...document.querySelectorAll('[role=menu] [role^=menuitem]')].some(e=>e.textContent.includes('Import Image')),5000)`);
  await click('[role=menu] [role^=menuitem]', 'Import Image');
  const fed = await evaluate(`(async()=>{if(!await window.__h.until(()=>window.__h.picks.length,15000))return "no picker";return window.__h.give(await window.__h.pattern(128,128).convertToBlob({type:"image/png"}),"p128x128.png")})()`);
  if (!String(fed).startsWith("fed p128x128.png ")) throw Error(`Import failed: ${fed}; ${await evaluate(`JSON.stringify({picks:window.__h.picks.length,inputs:[...document.querySelectorAll("input[type=file]")].map(e=>e.outerHTML),dialogs:[...document.querySelectorAll("[role=dialog],[role=alert],[role=status]")].map(e=>e.textContent.slice(0,300)),log:window.__h.log.slice(-10)})`)}`);
  const imported = await evaluate(`window.__h.until(()=>{const old=${prior}; const rows=JSON.parse(document.querySelector('[data-surface-id$=":raster-composite"]')?.getAttribute("data-layers-json")||"[]"); return rows.some(x=>x.imageKey&&!old.includes(x.imageKey));},180000)`);
  if (!imported) throw Error("Import did not produce an image layer");
  const data = await evaluate(`(async()=>{const f=await window.__h.exportAs("PNG"); if(!f) throw Error("PNG export failed"); return await new Promise((ok,fail)=>{const r=new FileReader(); r.onload=()=>ok(r.result); r.onerror=()=>fail(r.error); r.readAsDataURL(f[1]);});})()`);
  if (typeof data !== "string" || !data.startsWith("data:image/png;base64,")) throw Error("Export is not PNG");
  const decoded = await sharp(Buffer.from(data.split(",")[1], "base64")).ensureAlpha().raw().toBuffer({resolveWithObject:true});
  if (!decoded.info.width || !decoded.info.height || !decoded.data.some((v, i) => i % 4 === 3 && v)) throw Error("PNG has no visible pixels");
  if (decoded.info.width !== 128 || decoded.info.height !== 128) throw Error(`Unexpected export dimensions: ${decoded.info.width}x${decoded.info.height}`);
  for (let y = 0; y < 128; y++) for (let x = 0; x < 128; x++) {
    const offset = (y * 128 + x) * 4;
    const expected = [(x * 7 + y * 3) & 255, (x ^ y) & 255, ((x * y) >> 4) & 255, 255];
    if (expected.some((value, i) => decoded.data[offset + i] !== value)) throw Error(`PNG pixel mismatch at ${x},${y}: ${[...decoded.data.subarray(offset, offset + 4)]} expected ${expected}`);
  }
  console.log(`Passed Firefox PNG import and exact Sharp-decoded export: ${decoded.info.width}x${decoded.info.height}`);
  if (drawing) {
    const { verifyFirefoxBidiDrawing } = await import("./firefox-bidi-drawing.ts");
    await verifyFirefoxBidiDrawing({ evaluate, input: actions => command("input.performActions", { context, actions }), click }, prior, decoded);
    const health = JSON.parse(await evaluate(`JSON.stringify(window.__h.faults())`)) as { stopped: boolean; log: string[] };
    const faults = health.log.filter(line => line !== "uncaught ResizeObserver loop completed with undelivered notifications.");
    if (health.stopped || faults.length) throw Error(`Firefox Raster health failure: ${JSON.stringify({ stopped: health.stopped, faults })}`);
  }
  }
  await command("session.end");
} finally {
  socket?.close();
  browser.kill("SIGTERM");
  if (browser.exitCode === null) await Promise.race([new Promise<void>(ok => browser.once("exit", () => ok())), new Promise<void>(ok => setTimeout(() => { browser.kill("SIGKILL"); ok(); }, 3000))]);
  server.closeAllConnections(); server.close();
  await rm(profile, { recursive: true, force: true });
}
