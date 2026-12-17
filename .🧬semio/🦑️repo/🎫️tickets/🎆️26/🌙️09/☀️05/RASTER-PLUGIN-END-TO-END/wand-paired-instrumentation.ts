import assert from "node:assert/strict";

/** 🧭️ Instruments the generated adapter only; the original Wasm core and clock values remain unchanged. */
export function instrumentWandGuest(source:string):string {
 const lower="function _lowerImportBackwardsCompat(args) {", poll="poll: poll$1,";
 for(const anchor of [lower,poll,"wasi:clocks/monotonic-clock@0.2.12#now","semio:framework/pure@1.0.0#operationClockUs"]) assert.equal(source.split(anchor).length,2,"Expected one exact guest anchor: "+anchor);
 assert(!source.includes("__rasterWandProbe"),"Guest must not already be instrumented");
 const counter=`
 const p=globalThis.__rasterWandProbe ??= {monotonic:0,operation:0,rows:[],dropped:0,active:0,overlap:0};
 const name=args.importFn?.fnName; if(name==='wasi:clocks/monotonic-clock@0.2.12#now')p.monotonic++;else if(name==='semio:framework/pure@1.0.0#operationClockUs')p.operation++;
`;
 const wrapped=`poll: async (...args) => {
 const p=globalThis.__rasterWandProbe ??= {monotonic:0,operation:0,rows:[],dropped:0,active:0,overlap:0};
 const start=performance.timeOrigin+performance.now(), m=p.monotonic, o=p.operation, priorOverlap=p.overlap, overlap=p.active++>0; if(overlap)p.overlap++;
 try{return await poll$1(...args)} finally {const end=performance.timeOrigin+performance.now();p.active--;const row={start,end,monotonic:p.monotonic-m,operation:p.operation-o,overlap:overlap||p.overlap!==priorOverlap,stage:null};if(p.rows.length<50000)p.rows.push(row);else p.dropped++;}
},`;
 return source.replace(lower,lower+counter).replace(poll,wrapped);
}

/** 📨️ Captures actual reply identifiers and worker timing on the page without altering the response. */
export function instrumentWandTransport(source:string):string {
 const needle="if (message.kind === \"result\" && message.ok && message.timings) publishShardWorkerTurnSpans(message.timings, answeredAtEpochMs, entry.actorId);";
 assert.equal(source.split(needle).length,2,"Expected one shard timing publication anchor");
 return source.replace(needle,`if (message.kind === "result" && message.ok && message.timings) { publishShardWorkerTurnSpans(message.timings, answeredAtEpochMs, entry.actorId); if(globalThis.__rasterWandTurns){const p=globalThis.__rasterWandTurns;const row={requestId:message.requestId,actorId:entry.actorId,activationGeneration:String(entry.activationGeneration),slot:slot.index,answeredAtEpochMs,timings:message.timings};if(p.rows.length<50000)p.rows.push(row);else p.dropped++;} }`);
}
