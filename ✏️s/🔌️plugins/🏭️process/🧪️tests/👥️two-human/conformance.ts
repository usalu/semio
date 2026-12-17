/** 🧾 Checks a bounded Process conformance record against independently authenticated request bindings. Signature and journey-report verification belong to the caller. */
export function verifyProcessConformanceV1(value:unknown,expected:Readonly<{nonce:string;worker:string;sourceDigest:string}>):boolean {
 const record=(v:unknown):v is Record<string,unknown>=>typeof v==="object"&&v!==null&&!Array.isArray(v);
 const exact=(v:Record<string,unknown>,keys:readonly string[])=>Object.keys(v).length===keys.length&&keys.every(key=>Object.hasOwn(v,key));
 const hex=(v:unknown,n:number)=>typeof v==="string"&&v.length===n&&/^[a-f0-9]+$/.test(v);
 const name=(v:unknown)=>typeof v==="string"&&v.length>0&&v.length<=128;
 if(!record(value)||!exact(value,["version","nonce","worker","sourceDigest","runId","profileId","generation","bundleSha256","componentSha256","cases"]))return false;
 if(value.version!==1||typeof value.nonce!=="string"||!/^[a-f0-9]{32,64}$/.test(value.nonce)||!name(value.worker)||!hex(value.sourceDigest,64)||!hex(value.runId,32)||!name(value.profileId)||!hex(value.generation,64)||!hex(value.bundleSha256,64)||!hex(value.componentSha256,64))return false;
 if(value.nonce!==expected.nonce||value.worker!==expected.worker||value.sourceDigest!==expected.sourceDigest||!Array.isArray(value.cases)||value.cases.length!==8)return false;
 const journeys=["edit","cross-undo","concurrent","reconnect"],locales=["en","de"],seen=new Set<string>();
 for(const row of value.cases){
  if(!record(row)||!exact(row,["journey","locale","reportSha256"])||typeof row.journey!=="string"||!journeys.includes(row.journey)||typeof row.locale!=="string"||!locales.includes(row.locale)||!hex(row.reportSha256,64))return false;
  const key=row.journey+":"+row.locale;if(seen.has(key))return false;seen.add(key);
 }
 return seen.size===8;
}

/** 🧬 Identifies the already retained local Hub source and broker run. */
export type LocalProcessRetainedV1=Readonly<{sourceDigest:string;runId:string;profileId:string;catalogProfileId:string}>;
/** 📦 Identifies the already verified retained Process publication. */
export type LocalProcessPublicationV1=Readonly<{pointer:Readonly<{sourceCutDigest:string;profileId:string;generationId:string;bundleSha256:string}>;generation:string;bundleSha256:string;processComponentSha256:string}>;
/** 🧾 Identifies a report already accepted by the owning browser verifier. */
export type ProcessConformanceCaseV1=Readonly<{journey:string;locale:string;reportSha256:string}>;

/** 🧩 Binds checked local custody and verified report hashes; authentication and report verification remain the owner's responsibility. */
export function assembleLocalProcessConformanceV1(retained:LocalProcessRetainedV1,publication:LocalProcessPublicationV1,cases:readonly ProcessConformanceCaseV1[],nonce:string,worker:string){
 const pointer=publication.pointer;
 if(retained.sourceDigest!==pointer.sourceCutDigest||retained.catalogProfileId!==pointer.profileId||publication.generation!==pointer.generationId||publication.bundleSha256!==pointer.bundleSha256)throw Error("Retained session and Process publication disagree");
 const evidence={version:1,nonce,worker,sourceDigest:retained.sourceDigest,runId:retained.runId,profileId:retained.catalogProfileId,generation:publication.generation,bundleSha256:publication.bundleSha256,componentSha256:publication.processComponentSha256,cases:cases.map(row=>({...row}))};
 if(!verifyProcessConformanceV1(evidence,{nonce,worker,sourceDigest:retained.sourceDigest}))throw Error("Invalid complete Process conformance evidence");
 return evidence;
}
