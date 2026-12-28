/** ⏱️ Imports points into a fresh map in a private headless browser, reopens it and records the CPU profile of every thread while it opens. Usage: node open-profile.mjs <origin> <points> <named component wasm or -> <output folder> */
import { spawn } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
const [origin, points, named, out] = process.argv.slice(2);
mkdirSync(out, { recursive: true });
const home = mkdtempSync(join(out, "browser-"));
const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const browser = spawn("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", ["--headless=new", "--remote-debugging-port=9377", `--user-data-dir=${home}`, "--no-first-run", "--no-default-browser-check", "--window-size=1440,900", "about:blank"], { stdio: "ignore" });

/** 🏷️ Names of the largest core module of a component, by function index. */
function functionNames(path) {
  const bytes = readFileSync(path), names = new Map();
  const leb = (at) => { let value = 0, scale = 1, byte; do { byte = bytes[at++]; value += (byte & 127) * scale; scale *= 128; } while (byte > 127); return [value, at]; };
  const walk = (at, end, core) => {
    while (at < end) {
      const kind = bytes[at], [size, body] = leb(at + 1);
      if (!core && kind === 1 && size > 1e7) walk(body + 8, body + size, true);
      if (core && kind === 0) {
        let [length, start] = leb(body);
        if (bytes.toString("utf8", start, start + length) === "name") {
          for (let part = start + length; part < body + size;) {
            const sub = bytes[part]; let [span, inner] = leb(part + 1);
            if (sub === 1) { let count; [count, part] = leb(inner); while (count--) { let index, width; [index, part] = leb(part); [width, part] = leb(part); names.set(index, bytes.toString("utf8", part, part + width)); part += width; } }
            part = inner + span;
          }
        }
      }
      at = body + size;
    }
  };
  walk(8, bytes.length, false);
  return names;
}

try {
  let version;
  for (let attempt = 0; attempt < 60 && !version; attempt++) { await wait(250); version = await fetch("http://127.0.0.1:9377/json/version").then((reply) => reply.json()).catch(() => undefined); }
  const socket = new WebSocket(version.webSocketDebuggerUrl);
  await new Promise((resolve) => { socket.onopen = resolve; });
  let ordinal = 0;
  const pending = new Map(), sessions = new Map();
  const send = (method, params = {}, sessionId) => new Promise((resolve, reject) => { const id = ++ordinal; pending.set(id, { resolve, reject }); socket.send(JSON.stringify({ id, method, params, sessionId })); });
  let profiling = false;
  const start = async (session) => { await send("Profiler.enable", {}, session); await send("Profiler.setSamplingInterval", { interval: 1000 }, session); await send("Profiler.start", {}, session); };
  socket.onmessage = async ({ data }) => {
    const message = JSON.parse(data);
    if (message.id) { const waiter = pending.get(message.id); pending.delete(message.id); message.error ? waiter.reject(new Error(message.error.message)) : waiter.resolve(message.result); return; }
    if (message.method === "Target.attachedToTarget") {
      const { sessionId, targetInfo } = message.params;
      sessions.set(sessionId, `${targetInfo.type}:${targetInfo.url.slice(-60)}`);
      await send("Target.setAutoAttach", { autoAttach: true, waitForDebuggerOnStart: true, flatten: true }, sessionId).catch(() => {});
      if (profiling) await start(sessionId).catch(() => {});
      await send("Runtime.runIfWaitingForDebugger", {}, sessionId).catch(() => {});
    }
    if (message.method === "Target.detachedFromTarget") sessions.delete(message.params.sessionId);
  };
  const { targetId } = await send("Target.createTarget", { url: "about:blank" });
  const { sessionId: page } = await send("Target.attachToTarget", { targetId, flatten: true });
  await wait(300);
  const evaluate = async (expression) => (await send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true }, page)).result.value;
  const helpers = `globalThis.pause=(ms)=>new Promise((r)=>setTimeout(r,ms));globalThis.count=()=>document.body.innerText.match(/Position(?:s|en)\\n([\\d.,]+)/)?.[1]?.replace(/[.,]/g,"");globalThis.reach=async(n)=>{for(let i=0;i<1200;i++){if(count()===String(n))return Math.round(performance.now());await pause(50);}return "never, at "+count()+" "+document.body.innerText.slice(0,300);};`;
  await send("Page.enable", {}, page);
  await send("Page.navigate", { url: `${origin}/map/` }, page);
  await wait(6000);
  console.log("first open", await evaluate(`${helpers}(async()=>{ if(count()===undefined)[...document.querySelectorAll("button")].find((b)=>/Inspection|Inspektion/.test(b.textContent))?.click(); return reach(152); })()`));
  await wait(1500);
  console.log("import", await evaluate(`(async()=>{const canvas=[...document.querySelectorAll("canvas")].sort((a,b)=>b.clientWidth-a.clientWidth)[0],data=new DataTransfer();data.items.add(new File([JSON.stringify({type:"FeatureCollection",features:Array.from({length:${points}},(_,i)=>({type:"Feature",id:"p"+i,properties:{label:"P "+i},geometry:{type:"Point",coordinates:[-30+(i%40)*1.1,-20+Math.floor(i/40)*0.5]}}))})],"p.geojson"));const box=canvas.getBoundingClientRect();for(const type of ["dragenter","dragover","drop"])canvas.dispatchEvent(new DragEvent(type,{bubbles:true,cancelable:true,dataTransfer:data,clientX:box.x+box.width/2,clientY:box.y+box.height/2}));return reach(${152 + Number(points)});})()`));
  await wait(8000);
  profiling = named !== "-";
  if (profiling) await start(page);
  await send("Page.navigate", { url: `${origin}/map/?again` }, page);
  await wait(1200);
  console.log("reopen", await evaluate(`${helpers}reach(${152 + Number(points)})`));
  if (profiling) {
    const names = functionNames(named);
    for (const [session, label] of sessions) {
      const profile = (await send("Profiler.stop", {}, session).catch(() => undefined))?.profile;
      if (!profile) continue;
      const self = new Map(), total = new Map(), nodes = new Map(profile.nodes.map((node) => [node.id, node])), parents = new Map();
      for (const node of profile.nodes) for (const child of node.children ?? []) parents.set(child, node.id);
      const title = ({ callFrame: { functionName, url } }) => { const index = functionName.match(/^(?:wasm-function\[)?\$?(?:func)?(\d+)\]?$/)?.[1]; return (index && names.get(Number(index))) || functionName || `(anonymous ${url.slice(-30)})`; };
      let sum = 0;
      profile.samples.forEach((id, at) => {
        const spent = profile.timeDeltas[at] / 1000, seen = new Set(); sum += spent;
        self.set(title(nodes.get(id)), (self.get(title(nodes.get(id))) ?? 0) + spent);
        for (let node = id; node !== undefined; node = parents.get(node)) { const name = title(nodes.get(node)); if (!seen.has(name)) { seen.add(name); total.set(name, (total.get(name) ?? 0) + spent); } }
      });
      const table = (rows) => [...rows].sort((a, b) => b[1] - a[1]).slice(0, 130).map(([name, ms]) => `${ms.toFixed(0).padStart(7)} ${name}`).join("\n");
      const file = join(out, `${label.replace(/[^a-z0-9]+/gi, "-").slice(0, 70)}-${session.slice(0, 4)}.txt`);
      writeFileSync(file, `${label} ${sum.toFixed(0)} ms\n\nSELF\n${table(self)}\n\nTOTAL\n${table(total)}\n`);
      console.log(file, sum.toFixed(0), "ms, idle", (self.get("(idle)") ?? 0).toFixed(0));
    }
  }
} finally {
  browser.kill();
  await wait(1500);
  rmSync(home, { recursive: true, force: true });
}
process.exit(0);
