/** 🔬️ Adds bounded diagnostics to existing development modules for file-open ingress. */
export function instrumentRasterIngress(path,source,options={}){
 const markers=[];
 const before=(anchor,text,label)=>{const count=source.split(anchor).length-1;if(count!==1)throw Error(`raster ingress ${label}: expected one anchor, found ${count}`);source=source.replace(anchor,`${text}\n${anchor}`);markers.push(label)};
 const after=(anchor,text,label)=>{const count=source.split(anchor).length-1;if(count!==1)throw Error(`raster ingress ${label}: expected one anchor, found ${count}`);source=source.replace(anchor,`${anchor}\n${text}`);markers.push(label)};
 const pattern=(regex,text,label,where="before")=>{const matches=[...source.matchAll(regex)];if(matches.length!==1)throw Error(`raster ingress ${label}: expected one anchor, found ${matches.length}`);source=source.replace(regex,match=>where==="before"?`${text}\n${match}`:`${match}\n${text}`);markers.push(label)};
 if (path.includes("/📦️packages/") || (/^\s*(?:\/\*[^]*?\*\/\s*)?export\s*\{/u.test(source) && !/\b(?:async\s+)?function\s+(?:dispatchOpenedFiles|useRequestServiceOperationState|useOperationProgressSubscriptions|applyRequestFileOpenEffect)\b/u.test(source))) return {source,markers};
 if(path.endsWith("original-media-sender.ts")){

  pattern(/await sink\(\{\s*kind: "begin", loan: captured, name, mediaType, byteLength: size\s*\}\);/g,'globalThis.__ioProbe?.("original-media-begun", {size,mediaType,operationId});',"original-begun","after");
  pattern(/await sink\(\{\s*kind: "page", loan: captured, index, byteLength: bytes\.length\s*\}, bytes\);/g,'if (index % 256 === 0 || end === size) globalThis.__ioProbe?.("original-media-page", {operationId,index,completed:end,size});',"original-page","after");
  pattern(/await sink\(\{\s*kind: "complete", loan: captured\s*\}\);/g,'globalThis.__ioProbe?.("original-media-completing", {operationId,size});',"original-completing");
  pattern(/await sink\(\{\s*kind: "complete", loan: captured\s*\}\);/g,'globalThis.__ioProbe?.("original-media-completed", {operationId,size});',"original-completed","after");
  pattern(/\}\s*catch \(failure\) \{/g,'globalThis.__ioProbe?.("original-media-failed", {operationId,name:failure?.name,message:failure?.message,errors:failure?.errors?.map(error=>({name:error?.name,message:error?.message}))});',"original-failed","after");
 }else if(path.endsWith("blob-page-effect.ts")){
  const routes = /val\s*=\s*\(await routeBlobPageHostEffect\(actorId, effect.tag, input, signal\)\)\.val;/g;
  pattern(routes,'const drawBlobStart = effect.tag === "blob-write" ? performance.now() : null;', "blob-write-begin");
  pattern(routes,'if (drawBlobStart !== null) globalThis.__ioProbe?.("raster-blob-write-timing", {request: String(req), started: drawBlobStart, elapsed: performance.now() - drawBlobStart});', "blob-write-end", "after");

  pattern(/const message\s*=\s*\(error instanceof Error\s*\?\s*error\.message\s*:\s*String\(error\)\)\.slice\(0,\s*256\);/g,'globalThis.__ioProbe?.("blob-page-host-failed", {tag:effect.tag,request:String(req),name:error?.name,message});',"blob-page-host-error","after");
  pattern(/if \(plan\) \{\n\s*const raw\s*=\s*decoder\.decode/g,'if (plan || effect.tag === "blob-load") globalThis.__ioProbe?.("snapshot-blob-host-effect", {tag:effect.tag, plan, request:String(req)});',"snapshot-effect");
 }else if(path.endsWith("snapshot-blob-owner.ts")){
  pattern(/const \{ operation, kind \} = value;/g,'globalThis.__ioProbe?.("snapshot-blob-plan", {operation,kind,known:actor.known.size,active:actor.active?.operation??null});',"snapshot-plan-packet","after");
  const stackProbe = options.snapshotOwnerTrace ? 'const previousStackLimit = Error.stackTraceLimit; let compactStack; try { Error.stackTraceLimit = 32; compactStack = new Error().stack?.split(String.fromCharCode(10)).map(line => line.replace(/https?:[^ )]+/g, raw => { const position = raw.match(/:[0-9]+:[0-9]+$/)?.[0] ?? ""; const address = position ? raw.slice(0, -position.length) : raw; const file = decodeURIComponent(new URL(address).pathname); return file.split("/").slice(-3).join("/") + position; })).join(String.fromCharCode(10)); } finally { Error.stackTraceLimit = previousStackLimit; }' : '';
  pattern(/const scope = actor\?\.active;/g, stackProbe + 'globalThis.__ioProbe?.("snapshot-blob-read", {active:scope?.operation??null,ready:scope?.plan.complete()??false,roots:scope?.roots.size??0' + (options.snapshotOwnerTrace ? ',stack:compactStack' : '') + '});',"snapshot-blob-read","after");
 }else if(path.endsWith("💼️job-ledger/🟦️.ts")){
  pattern(/ledger\.set\(entry\.key,\s*owned\);/g,'globalThis.__ioProbe?.("raster-job-open", {kind:row.kind,job:String(row.job),instanceId:row.instanceId});',"job-open","after");
  pattern(/owned\.row\s*=\s*\{\s*\.\.\.owned\.row,\s*steps,\s*reportsProgress:[^\n]+?\};/g,'if (Math.floor(steps / 128) > Math.floor((owned.ioLastStep ?? 0) / 128) || progressed && !owned.ioProgress) { globalThis.__ioProbe?.("raster-job-step", {kind:owned.row.kind,job:String(owned.row.job),steps,progress:owned.row.reportsProgress}); owned.ioLastStep = steps; owned.ioProgress = owned.row.reportsProgress; }',"job-step","after");
  pattern(/ledger\.delete\(entry\.key\);/g,'globalThis.__ioProbe?.("raster-job-end", {kind:owned.row.kind,job:String(owned.row.job),steps:owned.row.steps,progress:owned.row.reportsProgress});',"job-end","after");
 }else if(path.endsWith("🛰️runtime-singletons/🟦️.ts")){
  pattern(/return step > 0 && step % Math\.max\(1, stride\) === 0;/g,'','crossed-poll-helper');
  source=source.replace(/function isolatedJobUiPollEverySteps\(step,\s*stride\s*=\s*128\)\s*\{\s*return step > 0 && step % Math\.max\(1, stride\) === 0;\s*\}/g,
    'function isolatedJobUiPollEverySteps(previousStep, step, stride = 128) { const interval = Math.max(1, stride); const crossed = step > previousStep && Math.floor(step / interval) > Math.floor(previousStep / interval); if (crossed) globalThis.__ioProbe?.("raster-crossed-poll", {previousStep,step}); return crossed; }');
  if(!source.includes('function isolatedJobUiPollEverySteps(previousStep, step,')) throw Error('crossed-poll helper replacement missing');
 }else if(options.snapshotOwnerTrace&&path.endsWith("🔁️turn-settle/🟦️.ts")){
  pattern(/const scoped = result\.effects\.length \? await settleScopedBlobPageReads\(actorId, result\.effects\)/g,'if (result.effects.some(effect => effect.tag === "blob-load")) globalThis.__ioProbe?.("snapshot-blob-turn-shape", {initial: result === initial, status: wireTurnStatusTag(result.status), effects:result.effects.map(effect => effect.tag), patches:result.uiPatches.length, deferredEvents, commandIngress:result.commandIngress?.tag ?? null, original:result.original != null, lifecycleReceipt:result.lifecycleReceipt != null, uiPatchReceipt:result.uiPatchReceipt != null, keys:Object.keys(result), typedAcks:typedOperationAcknowledgements(result).length});',"snapshot-blob-turn-shape");
 }else if(options.mediaTurns&&path.endsWith("🧵️turn-dispatch/🟦️.ts")){
  pattern(/export let sharedPluginTurnScheduler = null;/g,'const rasterQueuedTurns = new WeakMap();',"media-turn-queue");
  pattern(/const backpressure = enqueuePluginTurn\(actorId, payload, lane\);(?=\s*if \(backpressure\.kind === "rejected"\)\s*reject\(new Error\(`)/g,'rasterQueuedTurns.set(payload, performance.now());',"media-turn-enqueue");
  pattern(/const raw = await \(payload\.activation \? payload\.activation\.turn\(payload\.events, budget, payload\.commandPage\) : getShardClient\(\)\.turn\(actorId, payload\.events, budget, payload\.commandPage\)\);/g,'const rasterCrossStarted = performance.now();',"media-turn-cross-start");
  pattern(/const raw = await \(payload\.activation \? payload\.activation\.turn\(payload\.events, budget, payload\.commandPage\) : getShardClient\(\)\.turn\(actorId, payload\.events, budget, payload\.commandPage\)\);/g,'const rasterCrossReturned = performance.now();',"media-turn-cross-end","after");
  pattern(/for \(const waiter of payload\.waiters\)\s*waiter\.resolve\(result\);/g,'if (result.effects.some(effect => effect.tag === "blob-write")) { const queued = rasterQueuedTurns.get(payload); globalThis.__ioProbe?.("raster-worker-crossing-timing", {queue: queued === undefined ? null : rasterCrossStarted - queued, worker: rasterCrossReturned - rasterCrossStarted, settle: performance.now() - rasterCrossReturned, events:payload.events.length, effects:result.effects.length}); }',"media-turn-worker-timing");
 }else if(options.mediaTurns&&path.endsWith("🚚️handle-turn-drive/🟦️.ts")){
  pattern(/const exchange = createOriginalMediaExchange\(request, BigInt\(instanceId\), seq,/g,'let mediaTurnCount = 0, mediaSubmitMs = 0, mediaIntakeMs = 0;', "media-turn-totals");
  pattern(/const turn = await submitTurn\(actorId,\s*\[\s*\.\.\.acknowledgements,\s*\.\.\.(?:\(crossing\?\.events\s*\?\?\s*\[\]\)|crossing\?\.events\s*\?\?\s*\[\])\s*\],\s*\{\s*commandPage:\s*crossing\?\.page,\s*activation\s*,?\s*\}\);/g,'const mediaTurnStarted = blobEffectOwner ? performance.now() : null;', "media-turn-before-submit");
  pattern(/const turn = await submitTurn\(actorId,\s*\[\s*\.\.\.acknowledgements,\s*\.\.\.(?:\(crossing\?\.events\s*\?\?\s*\[\]\)|crossing\?\.events\s*\?\?\s*\[\])\s*\],\s*\{\s*commandPage:\s*crossing\?\.page,\s*activation\s*,?\s*\}\);/g,'if (mediaTurnStarted !== null) mediaSubmitMs += performance.now() - mediaTurnStarted;', "media-turn-after-submit", "after");
  pattern(/const observations = \[turn, \.\.\.accepted\.turns\];/g,'if (mediaTurnStarted !== null) { mediaTurnCount++; mediaIntakeMs += performance.now() - mediaTurnStarted; }', "media-turn-after-intake");
  pattern(/if \(effect\.tag === "blob-write"\) blobCompletions\.push\(await completeBlobPagePollEffect\(actorId, effect, blobEffectOwner\.signal\)\);/g,'if (effect.tag === "blob-write") { globalThis.__ioProbe?.("raster-media-turn-timing", {turns:mediaTurnCount, submit:mediaSubmitMs, intake:mediaIntakeMs}); mediaTurnCount = 0; mediaSubmitMs = 0; mediaIntakeMs = 0; }', "media-turn-at-write");
 }else if(options.paidWake&&path.endsWith("🚚️handle-turn-drive/🟦️.ts")){
  if(source.includes("paid.value ||= last.paidWork === true;"))return {source,markers:["live-paid-receipt-driver"]};
  pattern(/const progressed\s*=\s*\{\s*value:\s*false\s*\};/g,'const paid = { value: false };',"paid-receipt-batch","after");
  pattern(/step \+= 1;/g,'paid.value ||= last.paidWork === true;',"paid-receipt-aggregate","after");
  pattern(/\}, ISOLATED_JOB_STEP_LANE\);(?=\s*if \(outcome\.status)/g,'if (paid.value && live()) { globalThis.__ioProbe?.("raster-paid-drain",{instanceId,step,job:String(job)}); await turns.drainTypedOperations(instanceId); }',"paid-receipt-drain","after");
 }else if(path.endsWith("🚚️handle-turn-drive/🟦️.ts")){
  pattern(/const batch = isolatedJobStepsPerSerializedAdmission\(PLUGIN_JOB_STEPS_PER_YIELD\);\s*const progressed\s*=\s*\{/g,'const priorBatchStep = step;','crossed-poll-driver');
  const next=source.replace(/isolatedJobUiPollEverySteps\(step\)/g,'isolatedJobUiPollEverySteps(priorBatchStep, step)');
  if(next===source) throw Error('crossed-poll driver replacement missing');
  source=next;
  pattern(/if \(outcome\.status !== "running"\) \{\n\s*if \(live\(\)\) \{/g,
    'if (outcome.status !== "running") { const bytes = outcome.status === "failed" ? outcome.value.slice(0, 384) : undefined; globalThis.__ioProbe?.("raster-job-terminal", {kind,job:String(job),step,status:outcome.status,length:outcome.value.byteLength,head:bytes ? Array.from(bytes, byte => byte.toString(16).padStart(2, "0")).join("") : undefined,text:bytes ? new TextDecoder().decode(bytes) : undefined}); }',
    "isolated-job-terminal");
  pattern(/turnOutcomes\.push\(\{ instanceId, error \}\);\n\s*try \{\n\s*if \(live\(\)/g,
    'globalThis.__ioProbe?.("raster-job-drive-error", {kind,job:String(job),message:String(error)});',"isolated-job-drive-error");
  if (options.drainIsolated) {
   pattern(/if \(published \|\| isolatedJobUiPollEverySteps\(priorBatchStep, step\)\) requestIsolatedJobUiPoll\(\);/g,
     'if (kind === "semio.draw.mounted-vector" && Math.floor(step / 128) > Math.floor(priorBatchStep / 128)) { globalThis.__ioProbe?.("raster-explicit-drain",{instanceId,step,job:String(job)}); hostContinuations.schedule(() => void turns.drainTypedOperations(instanceId), 0, "operation-wake#" + instanceId); }',
     "isolated-actor-effect-drain","after");
  }
 }else if(path.endsWith("document-load-effects/🟦️.ts")){
  after("const { accept, readAs, importAction, multiple, args, maxFileBytes } = effect.requestFileOpen;",'globalThis.__ioProbe?.("raster-file-effect", {accept,readAs,importAction,multiple,maxFileBytes,current:isCurrentEffectOwner(effectOwner),instanceId:baseSession.instanceId});',"file-effect");
  pattern(/if\s*\(picked\.length\s*===\s*0\s*\|\|\s*!isCurrentEffectOwner\(effectOwner\)\)\s*return;/g,'globalThis.__ioProbe?.("raster-file-picked", {count:picked.length,selected:selected !== undefined,current:isCurrentEffectOwner(effectOwner),names:picked.map(file=>file.name)});',"picked");
  pattern(/if\s*\(!pluginEntry(?:\s*\|\|[^\n;]*)?\)\s*return;/g,'globalThis.__ioProbe?.("raster-file-plugin", {present:Boolean(pluginEntry),instanceId:baseSession.instanceId,actor:actor!==null,ownerMatches:pluginEntry?.handle===effectOwner.plugin});',"plugin");
  pattern(/const dispatchOne(?:\s*:\s*EffectDispatchOne)?\s*=\s*actor\s*===\s*null/g,'globalThis.__ioProbe?.("raster-file-read", {count:opened.length,files:opened.map(file=>({name:file.name,length:file.contents.length,png:file.contents.startsWith("data:image/png;base64,")})),current:isCurrentEffectOwner(effectOwner)});',"read");
  pattern(/const status\s*=\s*await importOpenedFilesV1\([^;\n]*\);/g,'globalThis.__ioProbe?.("raster-file-dispatch-done", {status,current:isCurrentEffectOwner(effectOwner)});',"dispatch-done","after");
  pattern(/if\s*\(selected\s*===\s*(?:undefined|void\s+0)\)\s*throw error;/g,'globalThis.__ioProbe?.("raster-file-error", {message:error instanceof Error?error.message:String(error),bounded:selected !== undefined});',"error");
 }else if(path.endsWith("media-import/🟦️.ts")){
  const chunk=/await dispatchOne\(importAction,\s*\{\s*\.\.\.retainedArgs,\s*\.\.\.importChunkArguments\(file\.name,\s*page,\s*multiple\s*\?\s*\{\s*index,\s*total\s*\}\s*:\s*(?:undefined|void\s+0)\)\s*\}\);/g;
  pattern(chunk,'globalThis.__ioProbe?.("raster-chunk-start", {action:importAction,index,chunk:page.chunk,chunks:page.chunkCount,length:page.payload.length});',"chunk-start");
  pattern(chunk,'globalThis.__ioProbe?.("raster-chunk-done", {action:importAction,index,chunk:page.chunk,chunks:page.chunkCount});',"chunk-done","after");
 }else if(path.endsWith("request-service-operation/🟦️.ts")){
  pattern(/const effects\s*=\s*decodeBrowserActorHostEffectsV1\(result\.hostEffects\);/g,'globalThis.__ioProbe?.("raster-actor-effects", {actionId,effects:effects.slice(0,12).map(effect=>Object.keys(effect).slice(0,6))});',"actor-effects","after");
  pattern(/await publishBrowserActorResult\(actor,\s*result,\s*effectOwner,[^;\n]*\);/g,'globalThis.__ioProbe?.("raster-actor-result", {actionId:invocation.address.actionId??invocation.address.commandId??null,outcome:result.outcome,reason:result.reason??null,mutationCount:result.mutationCount,hostEffects:result.hostEffects.length,historyPatches:result.historyPatches.length,committed:result.commit!==null});',"actor-result");
 }else if(path.endsWith("operation-subscriptions/🟦️.ts")){
  pattern(/return plugin\.subscribeOperationCompletions\(target\.instanceId,\s*\(completion\)\s*=>\s*\{/g,'globalThis.__ioProbe?.("raster-operation-completion", {instanceId:target.instanceId,operation:completion.operation,revision:completion.revision,fault:completion.fault?.fault?.code??null,effects:completion.requestedEffects.slice(0,12).map(effect=>typeof effect==="string"?effect:Object.keys(effect).slice(0,6))});',"operation-completion","after");
  pattern(/const unsubscribeOperations\s*=\s*plugin\.subscribeOperationProgress\(target\.instanceId,\s*\(progress(?::\s*OperationProgressV1)?\)\s*=>\s*\{/g,'globalThis.__ioProbe?.("raster-operation-progress", {instanceId:target.instanceId,keys:Object.keys(progress).slice(0,8),scope:progress.uiScope??null});',"operation-progress","after");
 }
 return {source,markers};
}

/** 📂️ Captures file and FileReader lifecycle only; payload bytes never enter the diagnostic. */
export function rasterReaderProbe(){
 const emit=(kind,data)=>globalThis.__ioProbe?.(kind,data);
 document.addEventListener("change",event=>{
  if(!(event.target instanceof HTMLInputElement)||event.target.type!=="file")return;
  emit("raster-file-change",{files:Array.from(event.target.files??[],file=>({name:file.name,size:file.size,type:file.type}))});
 },true);
 const original=FileReader.prototype.readAsDataURL;
 FileReader.prototype.readAsDataURL=function(file){
  emit("raster-reader-start",{size:file.size,type:file.type});
  this.addEventListener("loadend",()=>{const result=this.result;emit("raster-reader-end",{readyState:this.readyState,error:this.error?.name??null,length:typeof result==="string"?result.length:null,png:typeof result==="string"&&result.startsWith("data:image/png;base64,")})},{once:true});
  return original.call(this,file);
 };
}
