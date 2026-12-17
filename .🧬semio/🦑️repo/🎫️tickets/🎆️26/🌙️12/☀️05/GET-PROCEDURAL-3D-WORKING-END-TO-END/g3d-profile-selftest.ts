/** 🔬️ Self-test of the raw-CDP worker profiler used by g3d-profile-1212.ts: a busy dedicated worker must show non-idle samples. */
import { chromium } from "/Users/ueli/Documents/semio/.cache/b/d/m/j/82816453106c24a5663a/node_modules/playwright/index.mjs";
const PORT = 9334;
const browser = await chromium.launch({ args: [`--remote-debugging-port=${PORT}`] });
const page = await browser.newPage();
await page.goto("about:blank");
await page.evaluate(`const src='let x=0;onmessage=()=>{};const t=Date.now();while(Date.now()-t<4000){for(let i=0;i<1e5;i++)x+=Math.sqrt(i)}postMessage(x)';new Worker(URL.createObjectURL(new Blob([src])));`);
await page.waitForTimeout(500);
const list: any[] = await (await fetch(`http://127.0.0.1:${PORT}/json/list`)).json();
console.log(list.map(x => `${x.type} ${x.url.slice(0, 40)}`));
const w = list.find(x => x.type === "worker");
const ws = new WebSocket(w.webSocketDebuggerUrl); await new Promise(r => ws.onopen = r);
let id = 0; const pend = new Map<number, (v: any) => void>(); ws.onmessage = e => { const d = JSON.parse(String(e.data)); pend.get(d.id)?.(d.result ?? d.error); };
const send = (method: string, params = {}) => new Promise<any>(res => { const i = ++id; pend.set(i, res); ws.send(JSON.stringify({ id: i, method, params })); });
console.log(await send("Profiler.enable"), await send("Profiler.start"));
await new Promise(r => setTimeout(r, 2000));
const r = await send("Profiler.stop");
console.log(Object.keys(r), r.profile?.samples?.length, r.profile?.nodes?.slice(0, 5).map((n: any) => n.callFrame.functionName));
await browser.close(); process.exit(0);
