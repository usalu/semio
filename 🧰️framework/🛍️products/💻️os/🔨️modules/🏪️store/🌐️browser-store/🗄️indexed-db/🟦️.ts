import {BROWSER_STORE_POLICY_V1,BrowserStoreErrorV1,browserStoreRefusalV1,type RecordSetV1,type RecordStoreV1,type RecordTransactionV1} from "../🟦️.ts";
import {indexedRecordReadsV1,indexedTransactionDoneV1,readIndexedRecordPageV1} from "./📥️records/🟦️.ts";

/** 🗄️ The port on IndexedDB, committed with strict durability. A database written by a newer version is refused and left as it is; a newer version opening elsewhere closes this one.
 * @see https://developer.mozilla.org/docs/Web/API/IndexedDB_API */
export async function openIndexedRecordStoreV1(factory:IDBFactory|undefined=globalThis.indexedDB,name:string=BROWSER_STORE_POLICY_V1.name):Promise<RecordStoreV1>{
 if(factory===undefined)throw new BrowserStoreErrorV1("unavailable");
 let database:IDBDatabase;
 try{
  const request=factory.open(name,BROWSER_STORE_POLICY_V1.format);
  let abandoned=false;
  request.onupgradeneeded=()=>{
   if(abandoned){request.transaction?.abort();return;}
   for(const set of BROWSER_STORE_POLICY_V1.sets)if(!request.result.objectStoreNames.contains(set))request.result.createObjectStore(set);
  };
  database=await new Promise<IDBDatabase>((resolve,reject)=>{
   request.onblocked=()=>{abandoned=true;reject(new BrowserStoreErrorV1("unavailable"));};
   request.onsuccess=()=>{if(abandoned)request.result.close();else resolve(request.result);};
   request.onerror=()=>{if(!abandoned)reject(request.error);};
  });
 }catch(error){throw new BrowserStoreErrorV1(browserStoreRefusalV1(error),{cause:error});}
 return indexedRecords(database);
}

function indexedRecords(database:IDBDatabase):RecordStoreV1{
 const outdated=new Set<()=>void>();
 database.onversionchange=()=>{database.close();for(const listener of outdated)listener();};
 return Object.freeze({
  async transaction<T>(mode:"read"|"write",body:(records:RecordTransactionV1)=>Promise<T>):Promise<T>{
   const transaction=database.transaction([...BROWSER_STORE_POLICY_V1.sets],mode==="write"?"readwrite":"readonly",{durability:"strict"});
   const committed=indexedTransactionDoneV1(transaction,()=>new BrowserStoreErrorV1("failed"));
   committed.catch(()=>undefined);
   const store=(set:RecordSetV1):IDBObjectStore=>transaction.objectStore(set);
   let result:T;
   try{
    result=await body({
     ...indexedRecordReadsV1(transaction),
     page:(set,prefix,after,limit)=>readIndexedRecordPageV1(transaction,set,prefix,after,limit),
     put:(set,key,value)=>{store(set).put(value,[...key]);},
     delete:(set,key)=>{store(set).delete([...key]);},
    });
   }catch(error){try{transaction.abort();}catch{}throw error;}
   await committed;
   return result;
  },
  onOutdated:(listener:()=>void)=>{outdated.add(listener);},
  close:()=>database.close(),
 });
}
