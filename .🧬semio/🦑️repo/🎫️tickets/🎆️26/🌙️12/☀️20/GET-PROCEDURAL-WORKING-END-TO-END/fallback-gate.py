"""🚧️ Patches a site copy's shard worker so that one actor never has a command and an extension reply in progress at once: `fallback-gate.py <site>`; then `fallback-seal.ts <site>`."""
import sys

worker = f"{sys.argv[1]}/🔌️plugin-modules/🧵️shard/🟨️shard-worker.js"
text = open(worker).read()
gate = r'''
// 🚧️ FALLBACK: an edit command, an evaluation tick (first command page → settled) and an extension reply (`completed` event → settled) of one actor are never in progress
// together. Settled means a turn result that is neither `more-work` nor `command-pending`. The worker never holds a request (the host runs one
// turn of an actor at a time): what must wait is kept in arrival order, its turn runs empty, and it enters a later empty turn of the same actor.
const actorWorkGates = new Map();
function actorWorkGate(actorId) {
  let gate = actorWorkGates.get(actorId);
  if (!gate) actorWorkGates.set(actorId, gate = { holder: null, queue: [], deferredCommand: false, replay: null });
  return gate;
}
function admitActorWork(actorId, events, page) {
  const gate = actorWorkGate(actorId);
  const kind = page ? "command" : Array.isArray(events) && events.some((entry) => entry && entry.kind === "completed") ? "reply" : null;
  if (page) gate.replay = null;
  if (kind !== null) {
    const single = kind !== "command" || (page.cursor.pageIndex === 0 && page.cursor.pageCount === 1);
    if (!single || (gate.queue.length === 0 && (gate.holder === null || (gate.holder === "command" && kind === "command")))) {
      gate.holder = kind;
      if (page) gate.deferredCommand = false;
      return { events, page };
    }
    gate.queue.push({ kind, events, page });
    console.log("[gate] deferred " + kind + " behind " + gate.holder + " queue=" + gate.queue.length);
    return { events: [], page: undefined };
  }
  if (!page && gate.holder === null && gate.queue.length > 0 && Array.isArray(events) && events.length === 0) {
    const next = gate.queue.shift();
    gate.holder = next.kind;
    if (next.kind === "command") gate.deferredCommand = true;
    console.log("[gate] released " + next.kind + " queue=" + gate.queue.length);
    return { events: next.events, page: next.page };
  }
  return { events, page };
}
function settleActorWork(actorId, result) {
  const gate = actorWorkGate(actorId);
  if (!result) return result;
  const ingress = result.commandIngress?.tag;
  if (shardTurnStatusTag(result) !== "more-work" && ingress !== "command-pending") gate.holder = null;
  if (gate.deferredCommand) {
    if (ingress && ingress !== "idle") gate.replay = result.commandIngress;
    else if (gate.replay) result = { ...result, commandIngress: gate.replay };
  }
  if (gate.queue.length > 0) result = { ...result, status: { tag: "more-work" } };
  return result;
}
function actorWorkDue(actorId) {
  const gate = actorWorkGate(actorId);
  return gate.holder === null && gate.queue.length > 0;
}
'''
def swap(old, new, count=1):
    global text
    assert text.count(old) == count, (old, text.count(old))
    text = text.replace(old, new)

swap('self.addEventListener("message", async (event) => {', gate + '\nself.addEventListener("message", async (event) => {')
swap("let result = await actor.api.poll(admitted, msg.commandPage, undefined, msg.budget);\n", "const work = admitActorWork(actorId, admitted, msg.commandPage);\n        let result = settleActorWork(actorId, await actor.api.poll(work.events, work.page, undefined, msg.budget));\n")
swap("const heldCommand = !msg.commandPage;\n", "const heldCommand = !work.page;\n")
swap('while (driveStopped === "") {\n', 'while (driveStopped === "") {\n          if (actorWorkDue(actorId)) { driveStopped = "deferred"; break; }\n')
swap("result = await actor.api.poll([], undefined, undefined, msg.budget);\n          drivePolls += 1;\n", "result = settleActorWork(actorId, await actor.api.poll([], undefined, undefined, msg.budget));\n          drivePolls += 1;\n")
swap("polls.push(await actor.api.poll(batch, undefined, undefined, result.budget));\n", "const work = admitActorWork(actorId, batch, undefined);\n          polls.push(settleActorWork(actorId, await actor.api.poll(work.events, work.page, undefined, result.budget)));\n")
open(worker, "w").write(text)

# 🔁️ A refused evaluation hop stalls the chain until the next gesture: the shell repeats it (at most 12 times, 250 ms apart).
import glob
[shell] = glob.glob(f"{sys.argv[1]}/assets/*play-shell-*.js")
text = open(shell).read()
swap('return s.schedule(()=>{o(),r(t,e).catch(a=>console.error(`scheduled dispatch of "${t}" failed`,a))},n)',
     'return s.schedule(()=>{o();const l=c=>r(t,e).catch(a=>{console.error(`scheduled dispatch of "${t}" failed`,a),c<12&&/^flowEval/.test(t)&&/stale immutable document root|before any capacity was measured/.test(String(a))&&s.schedule(()=>l(c+1),250)});l(0)},n)')
open(shell, "w").write(text)

# 🪟️ The first edit mounts a saved document: a pass or extension answer captured before it keeps its requester (shellEffectOwnerIsCurrentV1),
# and an answer for a requester that really is gone is not a failure.
swap('function mGn(t,e){return gR(t.presentation,e.presentation)&&pGn(t.source,e.mounted,e.primary,e.spawned)}',
     'function mGn(t,e){const m=(a,b)=>{if(!a||!b||a.document!==null)return a;const i=globalThis.__semioFirst?.get(JSON.stringify([a.pluginId,a.appId,a.sessionInstanceId]));return i&&gR(i,b)&&gR(a,{...b,document:null})?b:a};return gR(m(t.presentation,e.presentation),e.presentation)&&pGn(m(t.source,e.mounted),e.mounted,e.primary,e.spawned)}')
swap('return{pluginId:t.pluginId,appId:t.app.id,controllerId:t.app.controllerId,sessionInstanceId:t.instanceId,document:r===void 0?null:{runtimeKey:r.runtimeKey,clientInstanceId:r.clientInstanceId,scope:r.scope==null?null:{...r.scope}}}}',
     'const q={pluginId:t.pluginId,appId:t.app.id,controllerId:t.app.controllerId,sessionInstanceId:t.instanceId,document:r===void 0?null:{runtimeKey:r.runtimeKey,clientInstanceId:r.clientInstanceId,scope:r.scope==null?null:{...r.scope}}};if(q.document){const f=globalThis.__semioFirst??=new Map,k=JSON.stringify([q.pluginId,q.appId,q.sessionInstanceId]);f.has(k)||f.set(k,q)}return q}')
swap('f.code!=="extension.request-cancelled"&&hj(', 'console.warn("[os-shell] extension fault "+n+" "+r+" "+f.code+": "+f.message),f.code!=="extension.request-cancelled"&&hj(')
swap('o.current.sealed(p,f.pluginId,f.instanceId)||Sg(y)||(con', 'o.current.sealed(p,f.pluginId,f.instanceId)||Sg(y)||y?.message==="extension.requester-retired"||(con')
open(shell, "w").write(text)


