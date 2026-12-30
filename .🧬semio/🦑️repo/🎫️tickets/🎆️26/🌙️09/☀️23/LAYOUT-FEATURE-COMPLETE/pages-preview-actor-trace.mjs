/** 🔎️ Observes dispatch in the exact recovered host without changing the shipped JavaScript. */
import { readFile } from "node:fs/promises";
import { join } from "node:path";

export async function observePreviewActorDispatch(page, site) {
  const asset = "chunk-QwOoZTvA.js";
  const source = await readFile(join(site, "assets", asset), "utf8").catch(error => {
    if (error.code === "ENOENT") return null;
    throw error;
  });
  if (source === null) return;
  const session = await page.context().newCDPSession(page);
  await session.send("Debugger.enable");
  const action = "(M.address.actionId ?? M.address.commandId)";
  const input = "(un.commandAddress?.commandId ?? un.action)";
  const requested = "(Xe.commandAddress?.commandId ?? Xe.action)";
  const markers = [
    ["r(i),e({...t.onChange,args:{...t.onChange.args,value:i}})", "t.onChange.action", "{measure:t.id,value:i}"],
    ["return!Lc.keep(bt,", "bt", "{openingGate:'held',action:bt,opening:wt,gateActive:Lc.active(),inputWindow:St.provenance.windowId}"],
    ["if(ut!==void 0)return ut;if(!o)return ze", requested, "{action:Xe.action,arguments:Xe.args,inputWindow:Pe.provenance.windowId}"],
    ['if(Gt!=="send")return', requested, "{admission:Gt,open:En.windowInstances?.length,hostWindow:wt}"],
    ["const z=m.sessionWorkRef.current.begin(D.session.pluginId", action, "{address:M.address,arguments:M.arguments,view:A.windowId,kind:V}"],
    ["return await w(I,F,B,", action, "{outcome:F.outcome,mutationCount:F.mutationCount,started:Boolean(F.started)}"],
    ["const Qi=await LMr(", input, "{action:un.action,command:un.commandAddress,targetWindow:gn,view:$n.windowId,inputWindow:Pe.provenance.windowId}"],
    ['if(xn==="view"&&Qi.kind==="applied"', input, "{kind:Qi.kind,reason:Qi.reason,detail:Qi.detail}"],
  ];
  const expressions = new Map();
  session.on("Debugger.breakpointResolved", ({ breakpointId }) => {
    if (expressions.has(breakpointId)) console.log("Preview actor resolved " + [...expressions.keys()].indexOf(breakpointId));
  });
  session.on("Debugger.paused", async pause => {
    try {
      for (const breakpoint of pause.hitBreakpoints ?? []) {
        const expression = expressions.get(breakpoint);
        if (expression === undefined) continue;
        const { result } = await session.send("Debugger.evaluateOnCallFrame", { callFrameId: pause.callFrames[0].callFrameId, expression: "(" + expression + ")", returnByValue: true });
        console.log("Preview actor " + JSON.stringify(result.value));
      }
    } finally {
      await session.send("Debugger.resume");
    }
  });
  for (const [needle, key, expression] of markers) {
    const index = source.indexOf(needle);
    if (index < 0) continue;
    const preceding = source.slice(0, index).split("\n");
    const result = await session.send("Debugger.setBreakpointByUrl", {
      urlRegex: "/assets/chunk-QwOoZTvA[.]js(?:[?]|$)",
      lineNumber: preceding.length - 1,
      columnNumber: preceding.at(-1).length,
      condition: "['setActivePage','nextPage','previousPage'].includes(" + key + ")",
    });
    expressions.set(result.breakpointId, expression);
  }
  console.log("Preview actor trace points " + expressions.size);
}
