import { strict as assert } from "node:assert";
import { basename } from "node:path";
import type { Page } from "playwright";

const targets = [
  { phase: "request-effect", text: 'const C=C4e(o.app,m||"importSnapshot");', state: "({instance:o.instanceId, owner:l.session.instanceId, action:m})" },
  { phase: "original-picked", text: "if(!l()||u.length===0)return await c()", state: "({instance:t.loan.instanceId, current:l(), effectCurrent:r(), exchangeCurrent:e.current(), files:u.length})" },
  { phase: "natural-picked", text: "for(const b of a){if(!f())return;const w=", state: "({instance:o, action:e, current:f(), files:a.length})" },
  { phase: "natural-send", text: "const I=l(w);try{await s(o,", state: "({instance:o, action:e, current:f(), file:w})" },
  { phase: "scoped-picked", text: "if(K.length===0||!L()||N&&!N.current())return;", state: "({instance:o.instanceId, owner:l.session.instanceId, current:L(), pickCurrent:N?.current(), files:K.length})" },
  { phase: "mesh-dispatch-ready", text: 'const Ue=async()=>E===null?T.handle.readAppDocumentArchive?.(o.instanceId):void 0,Ze=await Ue();', state: "({instance:o.instanceId, current:Y(), hosted:E!==null, selected:ct.map(file=>file.name)})" },
  { phase: "mesh-operation-entry", text: 'const g=await E$e(i);if(g===void 0)', state: "({instance:a.instanceId, action:i.action, current:l(), waited:h.waited})" },
  { phase: "mesh-operation-admitted", text: 'const y=vO({controllerId:n.app.controllerId,action:s},w);u.admit', state: "({instance:n.instanceId, action:s, operation:String(w.operation), generation:String(w.generationValue)})" },
  { phase: "mesh-operation-response", text: 'm.end(),(a.aborted||h)&&u.cancel()}await l(g,b)', offset: "await l(g,b)", state: "({instance:n.instanceId, action:s, started:w!==undefined, outcome:g.outcome, keys:Object.keys(g), outputKeys:Object.keys(g.output??{})})" },
  { phase: "mesh-operation-terminal", text: 'const _=SFr(E,d.aborted||!l(),Cee);', state: "({instance:a.instanceId, action:i.action, current:l(), aborted:d.aborted, terminal:E!==null, fault:E?.fault?.fault?.code})" },
  { phase: "mesh-import-outcome", text: 'xFr(Ne,Ze,Ue,()=>Je).then(async ve=>{', state: "({instance:o.instanceId, current:L(), attachments:Ne.length})" },
  { phase: "channel-subscribe", text: 'subscribeOperationCompletions:(u,f)=>{const h=d(u);', offset: "const h=d(u)", state: "({instance:u})" },
  { phase: "channel-completion", text: 'h.onOperationCompleted(S=>{const I=$rr(u),M=r3.get(u)??[];', offset: "const I=$rr(u)", state: "({instance:u, operation:String(S.operation), revision:String(S.revision)})" },
  { phase: "shell-completion", text: 'return w.subscribeOperationCompletions(y.instanceId,S=>{n(w,S),b(S),r(S.historyPatch,!1', offset: "n(w,S)", state: "({instance:y.instanceId, resultInstance:S.instanceId, operation:String(S.operation), effects:S.requestedEffects?.map(effect=>Object.keys(effect).join(',')), fault:S.fault?.fault?.code, message:S.fault?.fault?.message})" },
  { phase: "open-file-program", text: 'if(Ut===null||kt===void 0)throw new Error("natural-file.importer-unavailable")', state: "({file:St.name})" },
] as const;

/** 🔎️ Observes the installed bundle's file-import branches without changing their decisions. */
export async function traceInstalledWorkerImport(page: Page, asset: string): Promise<void> {
  const source = await Bun.file(asset).text();
  const client = await page.context().newCDPSession(page);
  await client.send("Debugger.enable");
  const phases = new Map<string, typeof targets[number]>();
  client.on("Debugger.paused", event => {
    void (async () => {
      try {
        const phase = event.hitBreakpoints?.map(id => phases.get(id)).find(Boolean);
        if (!phase) return;
        const frame = event.callFrames[0];
        const state = frame && await client.send("Debugger.evaluateOnCallFrame", { callFrameId: frame.callFrameId, expression: phase.state, returnByValue: true });
        console.log(JSON.stringify({ importTrace: phase.phase, state: state?.result.value, evaluationError: state?.exceptionDetails?.text }));
      } catch (error) {
        console.log(JSON.stringify({ importTraceError: String(error) }));
      } finally { await client.send("Debugger.resume").catch(() => undefined); }
    })();
  });

  for (const phase of targets) {
    const index = source.indexOf(phase.text);
    assert(index >= 0 && source.indexOf(phase.text, index + 1) < 0, "Installed import path must have a unique trace anchor: " + phase.phase);
    const offset = "offset" in phase ? phase.text.indexOf(phase.offset) : 0;
    const lines = source.slice(0, index + offset).split("\n");
    const result = await client.send("Debugger.setBreakpointByUrl", {
      urlRegex: "/assets/" + basename(asset).replaceAll(".", "[.]") + "$",
      lineNumber: lines.length - 1, columnNumber: lines.at(-1)!.length,
    });
    phases.set(result.breakpointId, phase);
  }
}
