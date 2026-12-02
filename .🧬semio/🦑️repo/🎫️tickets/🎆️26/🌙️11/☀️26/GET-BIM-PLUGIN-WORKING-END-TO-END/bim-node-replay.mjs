import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { parseBimReplay, parseBimReplayDiagnostic } from "./bim-replay-codec.mjs";

const args = process.argv.slice(2);
const file = args[0]; assert.ok(file, "usage: bim-node-replay.mjs CAPTURE [SESSION] [ACTOR]");
const input=await readFile(file, "utf8");
const diagnostic=process.env.BIM_NODE_REPLAY_DIAGNOSTIC === "1";
if (diagnostic) assert.ok(process.env.BIM_NODE_REPLAY_RAW && process.env.BIM_NODE_REPLAY_FAILURE, "diagnostic replay requires raw capture and failure evidence");
const capture = diagnostic ? parseBimReplayDiagnostic(input,await readFile(process.env.BIM_NODE_REPLAY_RAW,"utf8"),await readFile(process.env.BIM_NODE_REPLAY_FAILURE,"utf8")) : parseBimReplay(input);

if (process.env.BIM_NODE_REPLAY_VALIDATE_ONLY === "1") {
  console.log(JSON.stringify({ complete: !diagnostic, diagnosticPrefix: diagnostic, sessions: [...capture.sessions].map(([id, state]) => ({id, calls:state.calls.length})), publication:capture.footer.publication }));
  process.exit(0);
}
const started=performance.now();
const timeout=setTimeout(()=>{console.error("replay timed out");process.exit(2);},Number(process.env.BIM_NODE_REPLAY_TIMEOUT_MS ?? 120000));
assert.ok(typeof WebAssembly.Suspending === "function" && typeof WebAssembly.promising === "function", "Node JSPI unavailable");
const session = args[1] ?? (capture.sessions.size === 1 ? capture.sessions.keys().next().value : undefined);
assert.ok(session && capture.sessions.has(session), "select an exact worker session");
const records = capture.sessions.get(session).calls;
const actorIds = [...new Set(records.filter(row => row.kind === "actor-open").map(row => row.value.actorId))];
const actorId = args[2] ?? (actorIds.length === 1 ? actorIds[0] : undefined);
assert.ok(actorId && actorIds.includes(actorId), "select an exact actor");
const opens = records.filter(row => row.kind === "actor-open" && row.value.actorId === actorId);
assert.equal(opens.length, 1, "actor must have one captured admission");
const open = opens[0].value;
assert.ok(Object.hasOwn(open, "component") && Object.hasOwn(open, "guestTrace"), "capture lacks guest component options");
assert.equal(open.originalAdmission.operation, 1n, "original admission is not the first operation of a replayable stock");
assert.equal(open.originalAdmission.generation, 1n, "unsupported original admission generation");
const origin = new URL(process.env.BIM_NODE_PROBE_ORIGIN ?? "http://127.0.0.1:6304");
const base = new URL("/🔌️plugin-modules/🏬️bim/", origin);
const capturedUrl = new URL(open.moduleUrl); assert.equal(capturedUrl.origin, origin.origin); assert.equal(capturedUrl.pathname, new URL("🌉️bridge.js", base).pathname);
const readPublication = async () => {
  const request = url => fetch(url,{headers:{connection:"close"},signal:AbortSignal.timeout(4000)});
  const [receiptResponse, bridgeResponse] = await Promise.all([request(new URL("🧾️receipt.json",base)),request(capturedUrl)]);
  assert.ok(receiptResponse.ok && bridgeResponse.ok, "published component unavailable");
  return { receipt: await receiptResponse.json(), bridgeSha256:createHash("sha256").update(new Uint8Array(await bridgeResponse.arrayBuffer())).digest("hex") };
};
const publication = await readPublication(); assert.deepEqual(publication, capture.footer.publication, "published component or bridge changed");
const root = new URL("../../../../../../../", import.meta.url);
const { KernelOriginalBootstrapStock } = await import(new URL("🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/🏛️bootstrap/🟦️.ts",root));
const operation = { grant:open.originalAdmission.grant, fuel:open.originalAdmission.fuel, maximumElapsedUs:open.originalAdmission.maximumElapsedUs };
const stockGrant = Object.fromEntries(Object.entries(operation.grant).map(([key, amount]) => { assert.ok(Number.isSafeInteger(amount) && amount >= 0); const result = key === "maximumDepth" ? amount : amount * 4; assert.ok(Number.isSafeInteger(result)); return [key,result]; }));
assert.ok(Number.isSafeInteger(operation.fuel * 4));
const stock = new KernelOriginalBootstrapStock({version:1,operation,stock:{grant:stockGrant,fuel:operation.fuel*4,maximumElapsedUs:operation.maximumElapsedUs}});
const admission = stock.admit();
for (const key of ["operation", "generation", "fuel", "maximumElapsedUs"]) assert.equal(admission[key], open.originalAdmission[key]);
for (const key of Object.keys(stockGrant)) assert.equal(admission.grant[key],open.originalAdmission.grant[key]);
let hostMessages = 0;
globalThis.self = {postMessage(message){hostMessages++; console.log(JSON.stringify({kind:"host-message",index:hostMessages,envelopeKind:message?.frame?.envelope?.payload?.kind ?? message?.kind}));}};
const {createActorApi} = await import(capturedUrl.href);
let work = 0, receipts = 0;
const callbacks = {receipt(receipt){stock.receive(admission,receipt); work += receipt.workUnitsSpent; receipts++; if (receipts <= 16 || receipts % 256 === 0) console.log(JSON.stringify({kind:"work",receipt:receipts,turnWork:receipt.workUnitsSpent,totalWork:work}));},hold(refusal){stock.hold(admission,refusal); throw Error("original Source held",{cause:refusal});},async succeed(){return stock.succeed(admission);}};
const now=()=>BigInt(Math.floor(performance.now()*1000));
const loadCore=async url=>{const response=await fetch(url);assert.ok(response.ok,`core HTTP ${response.status}`);return WebAssembly.compileStreaming(response);};
const api=await createActorApi(actorId,open.activationGeneration,admission,now,callbacks,loadCore,open.component,open.guestTrace);
const maxPolls=Number(process.env.BIM_NODE_REPLAY_MAX_POLLS ?? 256); assert.ok(Number.isSafeInteger(maxPolls)&&maxPolls>0&&maxPolls<=100000);
let polls=0,closed=false,cutoff=false;
const poll=async(events,page,budget)=>{const result=await api.poll(events,page,undefined,budget); polls++; const patches=Array.isArray(result?.uiPatches)?result.uiPatches.length:undefined; const effects=Array.isArray(result?.effects)?result.effects.length:undefined; if(events.length || page || patches || effects || polls <= 16 || polls % 256 === 0) console.log(JSON.stringify({kind:"poll",poll:polls,eventKinds:events.map(event=>event.kind),status:result?.status,patches,effects,work},(_key,value)=>typeof value==="bigint"?value.toString():value));};
try {
 for (const row of records) {
  const v=row.value; if (row.kind === "actor-open" || v.actorId !== actorId) continue;
  if (row.kind === "poll") { if (polls >= maxPolls) {cutoff=true;break;} await poll(v.events,v.commandPage,v.budget); }
  else if (row.kind === "empty-polls") { for(let i=0;i<v.count;i++){if(polls>=maxPolls){cutoff=true;break;} await poll([],undefined,v.budget);} if(cutoff)break; }
  else if (row.kind === "resolve-effect") api.resolveEffect(v.payload.requestId,v.payload.value);
  else if (row.kind === "reject-effect") api.rejectEffect(v.payload.requestId,v.payload.message);
  else if (row.kind === "start-job") await api.startJob(v.job,v.jobKind,v.input);
  else if (row.kind === "step-job") await api.stepJob(v.job,v.budget);
  else if (row.kind === "cancel-job") await api.cancelJob(v.job);
  else if (row.kind === "restore") await api.restore(v.state);
  else if (row.kind === "codec") await api.codec(v.request);
  else if (row.kind === "checkpoint") await api.checkpoint();
  else if (row.kind === "take-download") await api.takeSegmentedDownloadChunk(v.instanceId,v.operationId);
  else if (row.kind === "hold-native-refusal") api.originalSource.holdNativeRefusal(v.refusal);
  else if (row.kind === "cancel-original") api.originalSource.cancel();
  else if (row.kind === "close-original") { const result=await api.closeOriginal(); stock.returnClosed(admission,result.sourceClosed); closed=true; }
  else throw Error(`unsupported recorded call ${row.kind}`);
 }
 console.log(JSON.stringify({kind:"replay-cutoff",diagnosticPrefix:diagnostic,polls,receipts,hostMessages,totalWork:work,cutoff,closed}));
 let postPublication;
 try { postPublication=await readPublication(); } catch (error) { if (error?.code !== "EPIPE" && error?.cause?.code !== "EPIPE") throw error; console.log(JSON.stringify({kind:"publication-recheck-retry",error:String(error)})); postPublication=await readPublication(); }
 assert.deepEqual(postPublication,publication,"publication changed during replay");
 console.log(JSON.stringify({kind:"replay-end",publicationStable:true}));
} finally { clearTimeout(timeout); console.log(JSON.stringify({kind:"replay-metrics",polls,receipts,hostMessages,totalWork:work,cutoff,closed,stock:"reconstructed fourfold fixture stock",elapsedMs:performance.now()-started,maxRssKiB:process.resourceUsage().maxRSS})); }
