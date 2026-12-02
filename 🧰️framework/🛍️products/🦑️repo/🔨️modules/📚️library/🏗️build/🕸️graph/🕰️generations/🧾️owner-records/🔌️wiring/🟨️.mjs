import{join}from"node:path";
import{createOwnerRecordStoreV1,renderOwnerRecordMessageV1}from"../🟨️.mjs";
import{createPartRecordStoreV1,retainedPartsV1}from"../🌐️part-records/🟨️.mjs";
import{createEnvPinStoreV1}from"../📌️env-pins/🟨️.mjs";
import{createWaveRecordPublisherV1}from"../📤️wave-publisher/🟨️.mjs";
import{withOwnerViewV1}from"../🪞️reader/🟨️.mjs";
import{createFleetPublisherV1,treeFingerprintV1}from"../🛰️fleet-exchange/🟨️.mjs";

/** 🔌️ The owner records of one generation store: the record store, the environment pin store and the part record store beside the generation files, the publisher the store calls after every wave (`onWave`) and the wrapper that serves current reads from the records (`wrap`). Texts go to `write` in the host's language. With a fleet `exchange` (and `identity()`, the registry identity) every record this machine writes is also published to the fleet store in the background, the reader fetches the parts and records the machine lacks from it, and `publishTree` publishes the part records of the newest pin once a whole read ended. The fragment documents of the retained records of every owner (derived here or fetched) are kept by the retirement of old generations (`liveParts`). */
export function createOwnerRecordsWiringV1({fs,root,implementation,implementationOf=()=>implementation,language,write=line=>{process.stderr.write(line+"\n");},now=Date.now,by="graph-"+process.pid,fleet,identity}){
 const stored=createOwnerRecordStoreV1({fs,root:join(root,"owner-records"),now}),pins=createEnvPinStoreV1({fs,root:join(root,"owner-pins"),now}),parts=createPartRecordStoreV1({fs,root:join(root,"owner-parts"),now}),say=(key,fields)=>write(renderOwnerRecordMessageV1(key,fields,language)),publisher=fleet&&identity?createFleetPublisherV1({exchange:fleet,records:stored,identity}):undefined,records=publisher?Object.freeze({...stored,async put(record){const wrote=await stored.put(record);if(wrote)publisher.schedule([record.name]);return wrote;}}):stored;
 return Object.freeze({records,pins,parts,fleet,settle:async()=>publisher?.idle(),async publishTree({signal}={}){
  await publisher?.idle();
  const pin=publisher?await pins.pin({signal}):undefined;
  if(!pin)return;
  const registry=await identity();
  await fleet.publishParts({identity:registry,env:pin.environment,tree:treeFingerprintV1({identity:registry,platform:fleet.platform,code:implementation,index:pin.index,facts:pin.facts}),parts,signal});
 },liveParts:async()=>{const retained=await retainedPartsV1(parts);return{...retained,fragments:[...new Set([...retained.fragments,...await stored.fragments()])],manifests:[(await pins.newest())?.head].filter(Boolean)};},onWave:createWaveRecordPublisherV1({records,implementationOf,now,by,say}),wrap:engine=>withOwnerViewV1(engine,{records:stored,pins,parts,implementation,fleet,say})});
}
