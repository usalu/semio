//! ⏱️ Samples worker execution briefly and prints only hot function locations.
import type { Page } from "playwright";
export async function beginWorkerSamplesV1(page: Page): Promise<() => Promise<void>> {
 const browser = page.context().browser(); if (!browser) throw Error("No browser for worker sampling");
 const cdp = await browser.newBrowserCDPSession(); const { targetInfos } = await cdp.send("Target.getTargets");
 const sessions: { id: string; send: (method: string) => Promise<any> }[] = [];
 const pending = new Map<string, (value: any) => void>(); let next = 0;
 const listener = (event: { sessionId: string; message: string }) => { const message = JSON.parse(event.message); if (message.id !== undefined) { const key = `${event.sessionId}:${message.id}`; pending.get(key)?.(message); pending.delete(key); } };
 cdp.on("Target.receivedMessageFromTarget", listener);
 for (const target of targetInfos.filter(target => target.type === "worker" && decodeURIComponent(target.url).includes("shard-worker")).slice(0, 8)) {
  const { sessionId } = await cdp.send("Target.attachToTarget", { targetId: target.targetId, flatten: false });
  const send = async (method: string) => { const id = ++next, key = `${sessionId}:${id}`; const answer = new Promise<any>(resolve => pending.set(key, resolve)); await cdp.send("Target.sendMessageToTarget", { sessionId, message: JSON.stringify({ id, method }) }); return Promise.race([answer, new Promise<null>(resolve => setTimeout(() => { pending.delete(key); resolve(null); }, 2000))]); };
  const enabled = await send("Profiler.enable"), started = await send("Profiler.start");
  if (enabled?.result && started?.result) sessions.push({ id: sessionId, send }); else { console.log("[PACKED WORKER SAMPLE] profiler-unavailable"); await cdp.send("Target.detachFromTarget", { sessionId }); }
 }
 return async () => {
  try { for (const session of sessions) {
   const stopped = await session.send("Profiler.stop"), profile = stopped?.result?.profile;
   if (!profile) { console.log("[PACKED WORKER SAMPLE] stop-timeout"); continue; }
   const counts = new Map<number, number>(); for (const id of profile.samples ?? []) counts.set(id, (counts.get(id) ?? 0) + 1);
   const nodes = new Map<number, any>(profile.nodes.map((node: any) => [node.id, node]));
   const hot = [...counts].sort((a,b) => b[1]-a[1]).slice(0, 5).map(([id,count]) => { const frame = nodes.get(id)?.callFrame; return { name: frame?.functionName, url: frame?.url?.split("/").pop(), line: frame?.lineNumber, column: frame?.columnNumber, count }; });
   const parents = new Map<number, number>(); for (const node of profile.nodes) for (const child of node.children ?? []) parents.set(child, node.id);
   const chain = []; let cursor: number | undefined = [...counts].sort((a,b) => b[1]-a[1])[0]?.[0];
   while (cursor !== undefined && chain.length < 16) { const frame = nodes.get(cursor)?.callFrame; chain.push({ name: frame?.functionName, url: frame?.url?.split("/").pop(), line: frame?.lineNumber, column: frame?.columnNumber }); cursor = parents.get(cursor); }
   console.log("[PACKED WORKER SAMPLE]", JSON.stringify({ samples: profile.samples?.length ?? 0, hot, chain }));
  }} finally { for (const session of sessions) await cdp.send("Target.detachFromTarget", { sessionId: session.id }).catch(() => {}); cdp.off("Target.receivedMessageFromTarget", listener); await cdp.detach(); }
 };
}
