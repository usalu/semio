import { chromium } from "playwright";
import { readFile, mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";

const [port, run] = process.argv.slice(2);
if (!/^\d{4,5}$/.test(port ?? "") || !/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/.test(run ?? "")) throw Error("profile port and run ID required");
const log = join(process.cwd(), ".cache/f/runs", run!, "output.log");
const wait = (ms: number) => new Promise(resolve => setTimeout(resolve, ms));
let browser: Awaited<ReturnType<typeof chromium.connectOverCDP>> | undefined;
for (let i = 0; i < 60 && !browser; i++) {
  try { browser = await chromium.connectOverCDP(`http://127.0.0.1:${port}`); } catch { await wait(1000); }
}
if (!browser) throw Error("profile browser CDP endpoint unavailable");
const cdp = await browser.newBrowserCDPSession();
const pending = new Map<number, { resolve: (value: any) => void; reject: (error: Error) => void }>();
let next = 0;
cdp.on("Target.receivedMessageFromTarget", event => {
  const message = JSON.parse(event.message), request = pending.get(message.id);
  if (!request) return;
  pending.delete(message.id);
  message.error ? request.reject(Error(JSON.stringify(message.error))) : request.resolve(message.result);
});
async function send(sessionId: string, method: string, params: object = {}) {
  const id = ++next;
  const result = new Promise<any>((resolve, reject) => pending.set(id, { resolve, reject }));
  await cdp.send("Target.sendMessageToTarget", { sessionId, message: JSON.stringify({ id, method, params }) });
  return await Promise.race([result, wait(10000).then(() => { throw Error(`CDP timeout: ${method}`); })]);
}
let target: string | undefined;
for (let i = 0; i < 120 && !target; i++) {
  const targets = (await cdp.send("Target.getTargets")).targetInfos.filter(t => t.type === "worker" && decodeURIComponent(t.url).includes("🎞️frame-worker.js/🟨️.js"));
  if (targets.length > 1) throw Error("profile frame worker is not unique");
  target = targets[0]?.targetId;
  if (!target) await wait(1000);
}
if (!target) throw Error("profile frame worker not found");
const { sessionId } = await cdp.send("Target.attachToTarget", { targetId: target, flatten: false });
try {
  await send(sessionId, "Profiler.enable");
  await send(sessionId, "Profiler.setSamplingInterval", { interval: 1000 });
  await send(sessionId, "Profiler.start");
  console.log("PROFILE_STARTED", target);
  let observed = false;
  for (let i = 0; i < 240; i++) {
    const text = await readFile(log, "utf8").catch(() => "");
    if (/chrome close sample phase=CloseDocument opportunities=64 .*scene_slot_free=false/.test(text)) { observed = true; break; }
    await wait(1000);
  }
  if (!observed) throw Error("close opportunity 64 was not observed within four minutes");
  await wait(2000);
  const { profile } = await send(sessionId, "Profiler.stop");
  const generated = join(import.meta.dir, "🗑️generated", "viewer-worker-profile");
  await mkdir(generated, { recursive: true });
  await writeFile(join(generated, "cpu.json"), JSON.stringify(profile));
  const counts = new Map<number, number>();
  for (const id of profile.samples ?? []) counts.set(id, (counts.get(id) ?? 0) + 1);
  const summary = profile.nodes.map((n: any) => ({ id: n.id, hits: counts.get(n.id) ?? 0, name: n.callFrame.functionName, url: n.callFrame.url })).filter((n: any) => n.hits).sort((a: any, b: any) => b.hits - a.hits).slice(0, 40);
  console.log("PROFILE_RESULT", JSON.stringify({ samples: profile.samples?.length ?? 0, durationUs: profile.endTime - profile.startTime, summary }));
} finally {
  await cdp.send("Target.detachFromTarget", { sessionId }).catch(() => {});
  await cdp.detach();
}
