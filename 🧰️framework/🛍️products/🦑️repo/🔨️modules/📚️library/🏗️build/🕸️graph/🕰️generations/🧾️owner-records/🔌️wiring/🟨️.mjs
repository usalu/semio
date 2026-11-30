import{join}from"node:path";
import{createOwnerRecordStoreV1,renderOwnerRecordMessageV1}from"../🟨️.mjs";
import{createPartRecordStoreV1}from"../🌐️part-records/🟨️.mjs";
import{createEnvPinStoreV1}from"../📌️env-pins/🟨️.mjs";
import{createWaveRecordPublisherV1}from"../📤️wave-publisher/🟨️.mjs";
import{withOwnerViewV1}from"../🪞️reader/🟨️.mjs";

/** 🔌️ The owner records of one generation store: the record store, the environment pin store and the part record store beside the generation files, the publisher the store calls after every wave (`onWave`) and the wrapper that serves current reads from the records (`wrap`). Texts go to `write` in the host's language. */
export function createOwnerRecordsWiringV1({fs,root,implementation,implementationOf=()=>implementation,language,write=line=>{process.stderr.write(line+"\n");},now=Date.now,by="graph-"+process.pid}){
 const records=createOwnerRecordStoreV1({fs,root:join(root,"owner-records"),now}),pins=createEnvPinStoreV1({fs,root:join(root,"owner-pins"),now}),parts=createPartRecordStoreV1({fs,root:join(root,"owner-parts"),now}),say=(key,fields)=>write(renderOwnerRecordMessageV1(key,fields,language));
 return Object.freeze({records,pins,parts,onWave:createWaveRecordPublisherV1({records,implementationOf,now,by,say}),wrap:engine=>withOwnerViewV1(engine,{records,pins,parts,implementation,say})});
}
