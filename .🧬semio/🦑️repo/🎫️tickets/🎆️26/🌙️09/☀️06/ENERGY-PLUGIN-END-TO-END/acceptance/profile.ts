/** 🔬️ Profiles the plugin workers while one key chord runs, or, with the chord "rename", while four renames of the first zone are saved.
 * usage: bun profile.ts <site folder> <profile.json> [chord] [seconds before] [seconds measured] */
import {writeFileSync} from "node:fs";
import {chromium} from "./site-context.ts";
import {control, deselect, families, listed, pick} from "./model.ts";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
const [folder, out, chord = "Meta+Enter", before = "4", during = "12"] = process.argv.slice(2);
const port = 9337, {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args: [`--remote-debugging-port=${port}`, "--enable-unsafe-webgpu", "--ignore-gpu-blocklist"]});
const page = await browser.newPage({viewport: {width: 1600, height: 1000}});
page.on("console", message => { if (message.type() !== "log") console.log("[page]", message.type(), message.text().slice(0, 400)); });
await page.goto(url + "?plugin=energy", {waitUntil: "domcontentloaded"});
await page.waitForFunction(() => document.documentElement.getAttribute("data-semio-os-ready") !== null && document.querySelector("[data-surface-id]"), undefined, {timeout: 120_000});
await page.waitForTimeout(4000);
const {webSocketDebuggerUrl} = await (await fetch(`http://127.0.0.1:${port}/json/version`)).json(), socket = new WebSocket(webSocketDebuggerUrl);
await new Promise(done => socket.addEventListener("open", done));
let id = 0; const waiting = new Map<number, (value: any) => void>(), workers = new Map<string, string>();
const send = (method: string, params = {}, sessionId?: string) => new Promise<any>(done => { waiting.set(++id, done); socket.send(JSON.stringify({id, method, params, sessionId})); });
const attach = (sessionId: string) => send("Target.setAutoAttach", {autoAttach: true, waitForDebuggerOnStart: false, flatten: true}, sessionId);
socket.addEventListener("message", ({data}) => {
  const message = JSON.parse(String(data));
  if (message.id) { waiting.get(message.id)?.(message.result ?? message.error); waiting.delete(message.id); return; }
  if (message.method === "Target.attachedToTarget") { const {sessionId, targetInfo} = message.params; workers.set(sessionId, `${targetInfo.type} ${decodeURIComponent(targetInfo.url).slice(-60)}`); void attach(sessionId); }
});
const {targetInfos} = await send("Target.getTargets"), target = targetInfos.find((info: any) => info.type === "page" && info.url.startsWith(url));
const {sessionId} = await send("Target.attachToTarget", {targetId: target.targetId, flatten: true});
await attach(sessionId);
await page.waitForTimeout(1500);
console.log([...workers.values()].join("\n"));
const began = performance.now(), said = async () => { const all = await page.evaluate(() => document.body.innerText), at = all.search(/energy simulation run|Run:|Generation|Result|final/u); console.log(`[${((performance.now() - began) / 1000).toFixed(1)} s]`, (all.match(/[^\n]*(Run:|records|Generation|weather|Weather source|Timestep|run: |Annual|ready to finalize|Heating|Cooling|refused|No energy simulation run)[^\n]*/gu) ?? []).slice(0, 6).join(" | ").slice(0, 600), at); };
const renames = chord === "rename", context = {page, errors: []} as any;
let field: any = null;
if (renames) {
  await deselect(context);
  await pick(context, (await listed(context, families().find(entry => entry.family === "zones")!))[0]!.key);
  field = await control(context, "zone.name.input");
} else await page.keyboard.press(chord);
for (let turn = 0; turn < 4; turn++) { await page.waitForTimeout(Number(before) * 250); await said(); }
const threads = [...workers].filter(([, name]) => name.startsWith("worker"));
const limited = (promise: Promise<any>, milliseconds: number) => Promise.race([promise, new Promise(done => setTimeout(() => done(null), milliseconds))]);
await Promise.all(threads.map(async ([session]) => { await limited(send("Profiler.enable", {}, session), 20_000); await limited(send("Profiler.setSamplingInterval", {interval: 1000}, session), 20_000); await limited(send("Profiler.start", {}, session), 20_000); }));
if (renames) for (const name of ["One", "Two", "Three", "Four"]) {await field.fill(name); await field.press("Enter"); await page.waitForTimeout(2000);}
else await page.waitForTimeout(Number(during) * 1000);
const profiles = await Promise.all(threads.map(async ([session, name]) => ({name, profile: (await limited(send("Profiler.stop", {}, session), 60_000))?.profile ?? null})));
writeFileSync(out!, JSON.stringify(profiles));
console.log(profiles.map(({name, profile}) => `${name}: ${profile ? profile.samples?.length + " samples" : "no answer"}`).join("\n"));
for (let turn = 0; turn < Number(process.argv[7] ?? 0); turn++) { await said(); await page.waitForTimeout(10_000); }
if (process.argv[7]) await page.screenshot({path: out + ".png"});
await browser.close(); server.close(); process.exit(0);
