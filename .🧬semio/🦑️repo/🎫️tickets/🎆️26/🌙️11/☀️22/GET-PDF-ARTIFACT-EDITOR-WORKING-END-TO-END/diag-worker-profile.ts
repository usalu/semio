import { join } from "node:path";
import { writeFileSync } from "node:fs";
import { chromium, root, session } from "./journey-kit.ts";

/** 🔬️ Shard worker CPU profile during the thesis open: attaches to every worker target over the browser DevTools socket and samples the V8 profiler (wasm frames included) between two offsets of the open.
 * Usage: `PDF_PANE_URL=http://127.0.0.1:6285/ PROFILE_FROM_S=40 PROFILE_FOR_S=20 bun diag-worker-profile.ts` from the workspace root; writes `🗑️generated/worker-profile.json`. */
const thesis = join(root, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🖼️assets/🎓️bachelor-thesis/🎓️bachelor-thesis.pdf");
const port = 9333;
const browser = await chromium.launch({ args: ["--in-process-gpu", `--remote-debugging-port=${port}`] });
const pane = await session(browser, "en-US", "diag-worker-profile");
const version = await (await fetch(`http://127.0.0.1:${port}/json/version`)).json() as { webSocketDebuggerUrl: string };
const socket = new WebSocket(version.webSocketDebuggerUrl);
await new Promise(resolve => { socket.onopen = resolve; });
let next = 1;
const waiting = new Map<number, (value: any) => void>();
const workers: { sessionId: string; url: string }[] = [];
socket.onmessage = event => {
  const message = JSON.parse(String(event.data));
  if (message.id !== undefined) waiting.get(message.id)?.(message);
  if (message.method === "Target.attachedToTarget" && /worker/u.test(message.params.targetInfo.type)) workers.push({ sessionId: message.params.sessionId, url: message.params.targetInfo.url });
};
const send = (method: string, params: object = {}, sessionId?: string) => new Promise<any>(resolve => { const id = next++; waiting.set(id, resolve); socket.send(JSON.stringify({ id, method, params, sessionId })); });
await send("Target.setAutoAttach", { autoAttach: true, waitForDebuggerOnStart: false, flatten: true });
const t0 = Date.now();
const open = pane.open(thesis, 900_000);
if (process.env.PROFILE_AFTER_OPEN === "1") { console.log("open", JSON.stringify(await open), Math.round((Date.now() - t0) / 1000), "s"); await Bun.sleep(Number(process.env.PROFILE_FROM_S ?? 15) * 1000); } else await Bun.sleep(Number(process.env.PROFILE_FROM_S ?? 40) * 1000);
const mainCdp = await pane.context.newCDPSession(pane.page);
await mainCdp.send("Profiler.enable"); await mainCdp.send("Profiler.setSamplingInterval", { interval: 500 }); await mainCdp.send("Profiler.start");
await new Promise(resolve => setTimeout(resolve, 1000));
const { targetInfos } = (await send("Target.getTargets")).result;
for (const target of targetInfos) if (/worker/u.test(target.type) && !workers.some(entry => entry.url === target.url)) {
  const attached = await send("Target.attachToTarget", { targetId: target.targetId, flatten: true });
  workers.push({ sessionId: attached.result.sessionId, url: target.url });
}
console.log("workers", JSON.stringify(workers.map(entry => entry.url.slice(-80))));
for (const worker of workers) { await send("Profiler.enable", {}, worker.sessionId); await send("Profiler.setSamplingInterval", { interval: 500 }, worker.sessionId); await send("Profiler.start", {}, worker.sessionId); }
await Bun.sleep(Number(process.env.PROFILE_FOR_S ?? 20) * 1000);
const profiles: { url: string; profile: any }[] = [];
profiles.push({ url: "MAIN", profile: (await mainCdp.send("Profiler.stop")).profile });
for (const worker of workers) { const stopped = await send("Profiler.stop", {}, worker.sessionId); profiles.push({ url: worker.url, profile: stopped.result?.profile }); }
writeFileSync(join(import.meta.dir, "🗑️generated", "worker-profile.json"), JSON.stringify(profiles));
for (const { url, profile } of profiles) {
  if (!profile) continue;
  const self = new Map<number, number>();
  const nodes = new Map<number, any>(profile.nodes.map((node: any) => [node.id, node]));
  profile.samples.forEach((id: number, index: number) => self.set(id, (self.get(id) ?? 0) + (profile.timeDeltas[index] ?? 0)));
  const byName = new Map<string, number>();
  for (const [id, time] of self) { const frame = nodes.get(id).callFrame; const key = `${frame.functionName || "(anon)"} ${frame.url.split("/").pop()}:${frame.lineNumber}`; byName.set(key, (byName.get(key) ?? 0) + time); }
  const total = [...byName.values()].reduce((sum, value) => sum + value, 0);
  console.log(`== ${url.slice(-60)} total ${Math.round(total / 1000)} ms`);
  for (const [key, time] of [...byName].sort((a, b) => b[1] - a[1]).slice(0, 40)) console.log(`${(time / 1000).toFixed(0).padStart(7)} ms ${(100 * time / total).toFixed(1).padStart(5)}%  ${key}`);
}
await browser.close();
process.exit(0);
