export type RecoveryCheckpoint = Readonly<{revision:number;savedAt:number;bytes:number;hash:string}>;
export type RecoverySnapshot = Readonly<{id:string;head:RecoveryCheckpoint;previous:RecoveryCheckpoint|null;proven:Readonly<{revision:number;savedAt:number;hash:string}>|null;references:readonly string[]}>;

/** 🧪️ Inspect or deliberately invalidate a head in a disposable acceptance profile after its editor closes. */
export async function recoveryCheckpoint(input:Readonly<{database:string;document:string;fault?:boolean;expected?:RecoverySnapshot}>):Promise<RecoverySnapshot>{
 const request=<T>(r:IDBRequest<T>)=>new Promise<T>((resolve,reject)=>{r.onsuccess=()=>resolve(r.result);r.onerror=()=>reject(r.error)});
 const open=indexedDB.open(input.database);open.onupgradeneeded=()=>open.transaction?.abort();const db=await request(open);
 try{
  const tx=db.transaction(["heads","checkpoints","references","meta"],"readonly");
  const done=new Promise<void>((resolve,reject)=>{tx.oncomplete=()=>resolve();tx.onabort=()=>reject(tx.error??Error("read aborted"))});
  const checkpoints=tx.objectStore("checkpoints"),range=IDBKeyRange.bound([input.document,0],[input.document,Number.MAX_SAFE_INTEGER]);
  const [head,keys,rows,refs,mark]=await Promise.all([request(tx.objectStore("heads").get([input.document])),request(checkpoints.getAllKeys(range)),request(checkpoints.getAll(range)),request(tx.objectStore("references").get([input.document])),request(tx.objectStore("meta").get(["proven",input.document])),done]);
  if(!head||!Number.isSafeInteger(head.revision)||head.revision<1)throw Error("head absent");
  const entries=keys.map((key,i)=>({revision:(key as IDBValidKey[])[1] as number,row:rows[i]})).filter(x=>Number.isSafeInteger(x.revision)&&x.revision<=head.revision).sort((a,b)=>b.revision-a.revision);
  const current=entries.find(x=>x.revision===head.revision),previous=entries.find(x=>x.revision<head.revision);
  const digest=async(bytes:Uint8Array)=>Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",bytes)),x=>x.toString(16).padStart(2,"0")).join("");
  const checked=async(entry:typeof current):Promise<RecoveryCheckpoint>=>{if(!entry||Object.prototype.toString.call(entry.row.bytes)!=="[object Uint8Array]"||!Number.isFinite(entry.row.savedAt)||await digest(entry.row.bytes)!==entry.row.sha256)throw Error("checkpoint is not exact");return {revision:entry.revision,savedAt:entry.row.savedAt,bytes:entry.row.bytes.byteLength,hash:entry.row.sha256}};
  const now=await checked(current),older=previous?await checked(previous):null,proven=mark?{revision:mark.revision,savedAt:mark.savedAt,hash:mark.sha256}:null;
  if(now.hash!==head.sha256||now.bytes!==head.bytes||now.savedAt!==head.savedAt)throw Error("head identity differs");
  if(!input.fault)return {id:input.document,head:now,previous:older,proven,references:[...(refs??[])].sort()};
  if(!older||current!.row.bytes[0]!==1)throw Error("no exact prior version or supported head");
  const observed={id:input.document,head:now,previous:older,proven,references:[...(refs??[])].sort()};
  if(!input.expected||JSON.stringify(observed)!==JSON.stringify(input.expected))throw Error("source snapshot changed before fault");
  const bytes=current!.row.bytes.slice();bytes[0]=0;const hash=await digest(bytes);
  await new Promise<void>((resolve,reject)=>{const write=db.transaction(["heads","checkpoints"],"readwrite"),heads=write.objectStore("heads"),held=write.objectStore("checkpoints"),a=heads.get([input.document]),b=held.get([input.document,now.revision]);let count=0;
   const check=()=>{if(++count!==2)return;const x=a.result,y=b.result;if(!x||!y||x.revision!==now.revision||x.sha256!==now.hash||x.bytes!==now.bytes||x.savedAt!==now.savedAt||y.sha256!==now.hash||y.savedAt!==now.savedAt||y.bytes.byteLength!==now.bytes||!y.bytes.every((v:number,i:number)=>v===current!.row.bytes[i])){write.abort();return}held.put({...y,bytes,sha256:hash},[input.document,now.revision]);heads.put({...x,sha256:hash},[input.document])};a.onsuccess=check;b.onsuccess=check;write.oncomplete=()=>resolve();write.onabort=()=>reject(write.error??Error("head changed during fault"));write.onerror=()=>reject(write.error);});
  return {id:input.document,head:{...now,hash},previous:older,proven,references:[...(refs??[])].sort()};
 }finally{db.close()}
}
