//! 🔬️ Captures a bounded worker stack without persisting user data.
import type { Page } from "playwright";
export async function inspectWorkerStacksV1(page: Page): Promise<void> {
 const browser = page.context().browser(); if (!browser) throw Error("No browser for worker inspection");
 const cdp = await browser.newBrowserCDPSession();
 try {
  const { targetInfos } = await cdp.send("Target.getTargets");
  for (const target of targetInfos.filter(target => target.type === "worker").slice(0, 8)) {
   const { sessionId } = await cdp.send("Target.attachToTarget", { targetId: target.targetId, flatten: false });
   let next = 0;
   const pending = new Map<number, (value: any) => void>();
   let resolvePause: (value: any) => void = () => {};
   const paused = new Promise<any>(resolve => { resolvePause = resolve; });
   const listener = (event: { sessionId: string; message: string }) => {
    if (event.sessionId !== sessionId) return;
    const message = JSON.parse(event.message);
    if (message.method === "Debugger.paused") resolvePause(message.params);
    if (message.id !== undefined) { pending.get(message.id)?.(message); pending.delete(message.id); }
   };
   cdp.on("Target.receivedMessageFromTarget", listener);
   const send = async (method: string, params = {}) => {
    const id = ++next;
    const answer = new Promise<any>(resolve => pending.set(id, resolve));
    await cdp.send("Target.sendMessageToTarget", { sessionId, message: JSON.stringify({ id, method, params }) });
    return Promise.race([answer, new Promise<null>(resolve => setTimeout(() => resolve(null), 1500))]);
   };
   try {
    const enabled = await send("Debugger.enable"), requested = await send("Debugger.pause");
    const evaluation = send("Runtime.evaluate", { expression: "void 0" });
    const result = await Promise.race([paused, new Promise<null>(resolve => setTimeout(() => resolve(null), 1500))]);
    console.log("[PACKED WORKER STACK]", JSON.stringify({ type: target.type, url: new URL(target.url).pathname.split("/").pop(), enabled: !!enabled?.result, requested: !!requested?.result, error: enabled?.error?.message ?? requested?.error?.message, reason: result?.reason ?? "pause-timeout", frames: result?.callFrames?.slice(0, 12).map((frame: any) => ({ name: frame.functionName, scriptId: frame.location?.scriptId, line: frame.location?.lineNumber, column: frame.location?.columnNumber, url: frame.url?.split("/").pop() })) ?? [] }));
    if (result) await send("Debugger.resume");
    const probe = await evaluation; console.log("[PACKED WORKER PROBE]", JSON.stringify({ url: new URL(target.url).pathname.split("/").pop(), answered: !!probe, error: probe?.error?.message }));
   } finally { cdp.off("Target.receivedMessageFromTarget", listener); await cdp.send("Target.detachFromTarget", { sessionId }).catch(() => {}); }
  }
 } finally { await cdp.detach(); }
}
