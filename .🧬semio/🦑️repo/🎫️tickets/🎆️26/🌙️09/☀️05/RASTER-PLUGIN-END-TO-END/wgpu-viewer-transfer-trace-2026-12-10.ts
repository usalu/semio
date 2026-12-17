export function instrumentViewerTransfer(source: string, queueTrace = false, captureArchive = false): string {
 const replace = (needle: string, value: string) => {
  if (source.split(needle).length !== 2) throw Error(`Viewer trace expected one site: ${needle}`);
  source = source.replace(needle, value);
 };
 replace(`loadAppDocumentArchive: (instanceId, archive, operation, generation) => {`, `loadAppDocumentArchive: (instanceId, archive, operation, generation) => { console.log("RASTER_VIEWER_TRANSFER",JSON.stringify({phase:"bridge",instanceId:String(instanceId),operation:String(operation),generation:String(generation),archiveBytes:archive?.byteLength??archive?.bytes?.byteLength??archive?.length??null}));
  ${captureArchive?`if(operation===undefined&&generation===undefined&&archive instanceof Uint8Array&&archive.byteLength<=16777216){const stride=16384;for(let offset=0;offset<archive.length;offset+=stride){const chunk=archive.subarray(offset,offset+stride);console.log("RASTER_VIEWER_ARCHIVE_CHUNK",String(instanceId),offset,archive.length,btoa(String.fromCharCode(...chunk)));}}`:""}`);
 replace(`    let completed = 0;
    for (;; ) {
      if (signal?.aborted)
        host.requestCancel();`, `    let completed = 0; let traceTurn = 0;
    for (;; ) {
      if (signal?.aborted)
        host.requestCancel();`);
 replace(`      if (step.kind === "finished") {
        if (step.outcome.kind === "ready")`, `      if (step.kind === "finished") {
        console.log("RASTER_VIEWER_TRANSFER",JSON.stringify({phase:"finished",name,operation:String(host.operation),completed,outcome:step.outcome.kind,...(step.outcome.kind==="fault"?{code:decodeFaultFromWire(step.outcome.fault,decodePackValue)?.code,detail:String(faultDisplayMessage(step.outcome.fault,decodePackValue)).slice(0,4096)}:{})}));
        if (step.outcome.kind === "ready")`);
 replace(`      const replyFrames = await this.ledger.send(step.command);
      const frame = documentArchiveLoadReplyV1(replyFrames, seq);
      const answer = frame ? host.answer(seq, frame) : { kind: "unanswered" };`, `      const sample = ++traceTurn <= 8 || (traceTurn & (traceTurn - 1)) === 0;
      if(sample) console.log("RASTER_VIEWER_TRANSFER",JSON.stringify({phase:"send-before",name,operation:String(host.operation),seq:String(seq),completed,turn:traceTurn}));
      let replyFrames;
      try { globalThis.__viewerArchiveSend=name==="loadDocumentArchive"?{instanceId:String(this.ledger.instanceId),operation:String(host.operation),seq:String(seq),turn:traceTurn}:undefined; let pending; try { pending=this.ledger.send(step.command); } finally { globalThis.__viewerArchiveSend=undefined; } replyFrames = await pending; } catch(error) { console.log("RASTER_VIEWER_TRANSFER",JSON.stringify({phase:"send-error",name,operation:String(host.operation),seq:String(seq),error:error instanceof Error?error.name:"unknown"})); throw error; }
      if(sample) console.log("RASTER_VIEWER_TRANSFER",JSON.stringify({phase:"send-after",name,operation:String(host.operation),seq:String(seq),frames:replyFrames.length,turn:traceTurn}));
      const frame = documentArchiveLoadReplyV1(replyFrames, seq);
      const answer = frame ? host.answer(seq, frame) : { kind: "unanswered" };
      if(answer.kind==="refused") console.log("RASTER_VIEWER_TRANSFER",JSON.stringify({phase:"refused",name,operation:String(host.operation),seq:String(seq),code:decodeFaultFromWire(answer.fault,decodePackValue)?.code,detail:String(faultDisplayMessage(answer.fault,decodePackValue)).slice(0,1024)}));
      if(sample || answer.kind !== "status") console.log("RASTER_VIEWER_TRANSFER",JSON.stringify({phase:"answer",name,operation:String(host.operation),seq:String(seq),kind:answer.kind,state:answer.status?.state,completed:answer.status?.completed,turn:traceTurn}));`);
 replace(`      if (answer.status ? answer.status.state === "pending" || answer.status.state === "running" : frame !== undefined && ("Error" in frame))
        await nextArchivePollTurnV1();`, `      if (answer.status ? answer.status.state === "pending" || answer.status.state === "running" : frame !== undefined && ("Error" in frame)) {
        if(traceTurn<=8) console.log("RASTER_VIEWER_TRANSFER",JSON.stringify({phase:"yield-before",name,operation:String(host.operation),seq:String(seq),turn:traceTurn}));
        await nextArchivePollTurnV1();
        if(traceTurn<=8) console.log("RASTER_VIEWER_TRANSFER",JSON.stringify({phase:"yield-after",name,operation:String(host.operation),seq:String(seq),turn:traceTurn}));
      }`);
 if(queueTrace) replace(`  const runQueuedTurn = async (instanceId, events, dispatch) => {
    try {
      const actorId = requireActorId(instanceId);
      await serializeWgpuActorCall(actorId, () => runQueuedTurnSerialized(instanceId, actorId, events), dispatch?.order);
    } catch (error) {
      turnOutcomes.push({ instanceId, error });
    }
  };`, `  const runQueuedTurn = async (instanceId, events, dispatch) => {
    const trace=globalThis.__viewerArchiveSend;
    if(trace && trace.instanceId===String(instanceId))console.log("RASTER_VIEWER_TRANSFER",JSON.stringify({phase:"queued-before",...trace}));
    try {
      const actorId = requireActorId(instanceId);
      await serializeWgpuActorCall(actorId, () => runQueuedTurnSerialized(instanceId, actorId, events), dispatch?.order);
      if(trace && trace.instanceId===String(instanceId))console.log("RASTER_VIEWER_TRANSFER",JSON.stringify({phase:"queued-after",...trace}));
    } catch (error) {
      if(trace && trace.instanceId===String(instanceId))console.log("RASTER_VIEWER_TRANSFER",JSON.stringify({phase:"queued-error",...trace,error:error instanceof Error?error.name:"unknown"}));
      turnOutcomes.push({ instanceId, error });
    }
  };`);
 return source;
}

export function instrumentViewerCli(source: string): string {
 const environment = `const env = Object.entries(config.environment ?? {});`;
 if(source.split(environment).length!==2)throw Error("Expected one isolated CLI environment");
 source=source.replace(environment,`const env = Object.entries({...config.environment, SEMIO_RUNTIME_DIAGNOSTICS: "1"});`);
 const start=`function consoleStream(writeLine) {`;
 if(source.split(start).length!==2)throw Error("Expected one CLI console stream");
 return source.replace(start,`function consoleStream(writeLine) {
 const downstream=writeLine;
 writeLine=(line)=>{if(line.startsWith("[TRACE] receiving exit=") && line.includes("exact=true")){const gate=/^\\[TRACE\\] receiving exit=([^ ]+)/.exec(line)?.[1]??"unknown";const counts=globalThis.__rasterReceivingCounts??=new Map;const quote=line.slice(line.indexOf(" quote="),line.indexOf(" quantum="));const key=counts.size<256||counts.has(gate+quote)?gate+quote:gate;const count=(counts.get(key)??0)+1;counts.set(key,count);if(count===1||(count&(count-1))===0)console.log("RASTER_GUEST_RECEIVING",line.slice(0,4096),"sample="+count);return;}downstream(line);};`);
}

export function instrumentViewerEnvironment(source: string): string {
 const getter=`getEnvironment() {\n        return _env;\n    }`;
 if(source.split(getter).length!==2)throw Error("Expected one compatibility environment getter");
 return source.replace(getter,`getEnvironment() {\n        return [..._env.filter(([key])=>key!=="SEMIO_RUNTIME_DIAGNOSTICS"),["SEMIO_RUNTIME_DIAGNOSTICS","1"]];\n    }`);
}
