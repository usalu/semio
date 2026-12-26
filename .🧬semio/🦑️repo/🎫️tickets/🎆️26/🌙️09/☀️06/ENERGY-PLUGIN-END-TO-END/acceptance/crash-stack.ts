/** 🧨️ Attaches to every worker of a browser started with a debugging port and records the wasm call stack of each trap.
 * usage: const stop = await recordTraps(9338, "/path/traps.json") */
import {writeFileSync} from "node:fs";
export async function recordTraps(port: number, out: string): Promise<() => void> {
  const {webSocketDebuggerUrl} = await (await fetch(`http://127.0.0.1:${port}/json/version`)).json(), socket = new WebSocket(webSocketDebuggerUrl), traps: {reason: string; frames: string[]}[] = [];
  await new Promise(done => socket.addEventListener("open", done));
  let id = 0;
  const send = (method: string, params = {}, sessionId?: string) => socket.send(JSON.stringify({id: ++id, method, params, sessionId}));
  const attach = (sessionId?: string) => send("Target.setAutoAttach", {autoAttach: true, waitForDebuggerOnStart: false, flatten: true}, sessionId);
  socket.addEventListener("message", ({data}) => {
    const message = JSON.parse(String(data));

    if (message.method === "Target.attachedToTarget") {
      const {sessionId, targetInfo} = message.params;

      attach(sessionId);
      if (targetInfo.type === "worker") { send("Debugger.enable", {maxScriptsCacheSize: 1}, sessionId); send("Debugger.setPauseOnExceptions", {state: "all"}, sessionId); }
    }
    if (message.method === "Debugger.paused") {
      if (process.env.ENERGY_TRAPS_SAY) console.log("[pause]", String(message.params.data?.description ?? message.params.reason).slice(0, 120), message.params.callFrames.length);
      const {data: thrown, callFrames, reason} = message.params, text = String(thrown?.description ?? thrown?.value ?? reason);

      if (/RuntimeError|unreachable|guest-panic/u.test(text) && callFrames.length > 3) { traps.push({reason: text.slice(0, 200), frames: callFrames.map((frame: any) => frame.functionName)}); writeFileSync(out, JSON.stringify(traps)); }
      send("Debugger.resume", {}, message.sessionId);
    }
  });
  attach();
  return () => socket.close();
}
