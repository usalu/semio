const database='semio-acoustic-room',store='ledger',key='semio-acoustic-room-journal';
export async function readLedger(page){
 return page.evaluate(async({database,store,key})=>{
  const db=await new Promise((resolve,reject)=>{const request=indexedDB.open(database,1);request.onupgradeneeded=()=>request.transaction.abort();request.onsuccess=()=>resolve(request.result);request.onerror=()=>reject(request.error)});
  try{const raw=await new Promise((resolve,reject)=>{const request=db.transaction(store,'readonly').objectStore(store).get(key);request.onsuccess=()=>resolve(request.result);request.onerror=()=>reject(request.error)});return raw==null?null:JSON.parse(raw)}finally{db.close()}
 },{database,store,key}).catch(error=>{if(/AbortError|NotFoundError/.test(String(error)))return null;throw error});
}
export async function waitLedger(page,predicate,description,timeout=12000){
 const deadline=Date.now()+timeout;let last;
 while(Date.now()<deadline){last=await readLedger(page);if(predicate(last))return last;await new Promise(resolve=>setTimeout(resolve,50))}
 throw new Error(description+': timed out; last ledger '+JSON.stringify(last));
}
