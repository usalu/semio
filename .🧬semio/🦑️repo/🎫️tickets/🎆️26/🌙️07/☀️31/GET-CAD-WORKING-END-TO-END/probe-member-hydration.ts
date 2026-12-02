import { writeFile } from "node:fs/promises";
import { join } from "node:path";
import { boot, chromium, observeArchiveLoads, out, readArchiveLoads, session } from "./journey-kit.ts";

const digest = "3b574bffaa5e62212e838c636afaad94e1cd88a81b91d70997beac4c2089487b";
const codeLocations = [66_772_608, 63_786_594];
const phaseOffset = 39_312;
const sampled = new Set<number>();
const browser = await chromium.launch();
const run = await session(browser, "en");
const portal = await run.context.newCDPSession(run.page);
const responses = new Map<number, (message: any) => void>();
const pendingScripts = new Map<string, string>();
let sequence = 0;
let lastChange = 0;

function send(sessionId: string, method: string, params = {}) {
  const id = ++sequence;
  return new Promise<any>((resolve, reject) => {
    responses.set(id, message => message.error ? reject(new Error(JSON.stringify(message.error))) : resolve(message.result));
    void portal.send("Target.sendMessageToTarget", { sessionId, message: JSON.stringify({ id, method, params }) }).catch(reject);
  });
}

portal.on("Target.attachedToTarget", ({ sessionId, targetInfo }) => {
  void (async () => {
    console.log("Worker attachment", targetInfo.type, targetInfo.url);
    try {
      if (targetInfo.type === "worker") await send(sessionId, "Debugger.enable");
    } finally {
      await send(sessionId, "Runtime.runIfWaitingForDebugger");
    }
  })().catch(console.error);
});
portal.on("Target.receivedMessageFromTarget", ({ sessionId, message }) => {
  const event = JSON.parse(message);
  if (event.id) {
    responses.get(event.id)?.(event);
    responses.delete(event.id);
    return;
  }
  const data = event.params;
  if (event.method === "Debugger.scriptParsed" && data.scriptLanguage === "WebAssembly") {
    console.log("Wasm script", data.scriptId, data.url, data.endColumn, data.codeOffset);
    if (data.endColumn < 300_000_000) return;
    pendingScripts.set(sessionId, data.scriptId);
    for (const columnNumber of codeLocations) {
      void send(sessionId, "Debugger.setBreakpoint", { location: { scriptId: data.scriptId, lineNumber: 0, columnNumber } })
        .then(result => console.log("Hydration breakpoint", result))
        .catch(console.error);
    }
  }
  if (event.method !== "Debugger.paused") return;
  void (async () => {
    try {
      const frame = data.callFrames[0];
      if (frame.location.scriptId !== pendingScripts.get(sessionId)) return;
      const offset = frame.location.columnNumber > 65_000_000 ? phaseOffset + 46_688 : phaseOffset;
      const evaluate = (expression: string) => send(sessionId, "Debugger.evaluateOnCallFrame", { callFrameId: frame.callFrameId, expression, returnByValue: true, silent: true });
      const result = await evaluate(`(() => {
        const local = typeof locals === "undefined" ? null : locals;
        const mem = typeof memories === "undefined" ? null : memories;
        const ptr = typeof $var1 === "undefined" ? local?.$var1 : $var1;
        const memory = mem?.$memory0 ?? (typeof $memory0 === "undefined" ? null : $memory0);
        return { ptr, phase: ptr && memory ? new Uint8Array(memory.buffer ?? memory)[ptr+${offset}] : null };
      })()`);
      const phase = result.result?.value?.phase;
      if (typeof phase !== "number" || !sampled.has(phase)) {
        console.log("Hydration phase", JSON.stringify(result));
        if (typeof phase === "number") sampled.add(phase);
        lastChange = Date.now();
      }
      if (typeof phase !== "number") {
        for (const scope of frame.scopeChain) {
          if (!scope.object.objectId) continue;
          const properties = await send(sessionId, "Runtime.getProperties", { objectId: scope.object.objectId, ownProperties: true });
          console.log("Wasm scope", scope.type, JSON.stringify(properties.result?.slice(0, 10)));
        }
      }
    } finally {
      await send(sessionId, "Debugger.resume");
    }
  })().catch(console.error);
});

try {
  console.log("Digest-bound diagnostic", digest);
  await portal.send("Target.setAutoAttach", { autoAttach: true, waitForDebuggerOnStart: true, flatten: false });
  await observeArchiveLoads(run.page);
  const beacon = await boot(run);
  console.log("Startup beacon", beacon);
  const deadline = Date.now() + 55_000;
  while (Date.now() < deadline && (!lastChange || Date.now() - lastChange < 6_000)) await run.page.waitForTimeout(500);
  console.log("Observed archive admissions", JSON.stringify(await readArchiveLoads(run.page)));
  console.log("Observed hydration discriminants", [...sampled].join(","));
  await writeFile(join(out, "probe-member-hydration.json"), JSON.stringify({ digest, phases: [...sampled] }));
  if (sampled.size === 0) process.exitCode = 1;
} finally {
  await browser.close();
}
