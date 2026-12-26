/** 🛑️ Pauses every worker of a browser at one byte offset of its wasm module (once `first` has run), records the call stacks of the last 400 pauses with the value of ENERGY_READ in each (a script over `locals` and `memories`), and goes on.
 * usage: const stop = await breakAt(9338, offset, "/path/hits.json") */
import {writeFileSync} from "node:fs";
export async function breakAt(port: number, offset: number, out: string, first = offset): Promise<() => void> {
  const {webSocketDebuggerUrl} = await (await fetch(`http://127.0.0.1:${port}/json/version`)).json(), socket = new WebSocket(webSocketDebuggerUrl), hits: {frames: string[]; locals: string[]}[] = [];
  await new Promise(done => socket.addEventListener("open", done));
  let id = 0;
  const waiting = new Map<number, (result: any) => void>();
  const send = (method: string, params = {}, sessionId?: string) => new Promise<any>(done => {waiting.set(++id, done); socket.send(JSON.stringify({id, method, params, sessionId}));});
  const attach = (sessionId?: string) => send("Target.setAutoAttach", {autoAttach: true, waitForDebuggerOnStart: false, flatten: true}, sessionId);
  const script = new Map<string, string>(), at = (sessionId: string, column: number) => send("Debugger.setBreakpoint", {location: {scriptId: script.get(sessionId), lineNumber: 0, columnNumber: column}}, sessionId);
  let armed = first === offset;
  socket.addEventListener("message", async ({data}) => {
    const message = JSON.parse(String(data));
    if (message.id) {waiting.get(message.id)?.(message.result ?? message.error); waiting.delete(message.id); return;}
    const {method, params, sessionId} = message;
    if (method === "Target.attachedToTarget") {void attach(params.sessionId); if (params.targetInfo.type === "worker") void send("Debugger.enable", {maxScriptsCacheSize: 1}, params.sessionId);}
    if (method === "Debugger.scriptParsed" && params.scriptLanguage === "WebAssembly" && params.endColumn > offset) {script.set(sessionId, params.scriptId); console.log("[break]", params.endColumn, JSON.stringify(await at(sessionId, first)).slice(0, 160));}
    if (method === "Debugger.paused" && !armed) {
      armed = true;
      await send("Debugger.removeBreakpoint", {breakpointId: params.hitBreakpoints[0]}, sessionId);
      console.log("[armed]", JSON.stringify(await at(sessionId, offset)).slice(0, 120));
      void send("Debugger.resume", {}, sessionId);
      return;
    }
    if (method === "Debugger.paused") {
      hits.push({frames: params.callFrames.map((frame: any) => frame.functionName), locals: [String((await send("Debugger.evaluateOnCallFrame", {callFrameId: params.callFrames[0].callFrameId, expression: process.env.ENERGY_READ ?? "0", returnByValue: true}, sessionId)).result?.value)]});
      if (hits.length > 400) hits.shift();
      void send("Debugger.resume", {}, sessionId);
    }
  });
  void attach();
  return () => {writeFileSync(out, JSON.stringify(hits)); socket.close();};
}
