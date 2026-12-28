import {BROWSER_STORE_POLICY_V1,BrowserStoreErrorV1,browserStoreRefusalV1,type RecordKeyV1,type RecordSetV1,type RecordStoreV1,type RecordTransactionV1} from "../🟦️.ts";

const settled=<T>(request:IDBRequest<T>):Promise<T>=>new Promise((resolve,reject)=>{request.onsuccess=()=>resolve(request.result);request.onerror=()=>reject(request.error);});
const keys=(prefix:RecordKeyV1):IDBKeyRange|undefined=>prefix.length?IDBKeyRange.bound([...prefix],[...prefix,[]],false,true):undefined;

/** 🗄️ The port on IndexedDB, committed with strict durability. A database written by a newer version is refused and left as it is; a newer version opening elsewhere closes this one.
 * @see https://developer.mozilla.org/docs/Web/API/IndexedDB_API */
export async function openIndexedRecordStoreV1(factory:IDBFactory|undefined=globalThis.indexedDB,name:string=BROWSER_STORE_POLICY_V1.name):Promise<RecordStoreV1>{
 if(factory===undefined)throw new BrowserStoreErrorV1("unavailable");
 let database:IDBDatabase;
 try{
  const request=factory.open(name,BROWSER_STORE_POLICY_V1.format);
  request.onupgradeneeded=()=>{for(const set of BROWSER_STORE_POLICY_V1.sets)if(!request.result.objectStoreNames.contains(set))request.result.createObjectStore(set);};
  database=await settled(request);
 }catch(error){throw new BrowserStoreErrorV1(browserStoreRefusalV1(error),{cause:error});}
 const outdated=new Set<()=>void>();
 database.onversionchange=()=>{database.close();for(const listener of outdated)listener();};
 return Object.freeze({
  async transaction<T>(mode:"read"|"write",body:(records:RecordTransactionV1)=>Promise<T>):Promise<T>{
   const transaction=database.transaction([...BROWSER_STORE_POLICY_V1.sets],mode==="write"?"readwrite":"readonly",{durability:"strict"});
   const committed=new Promise<void>((resolve,reject)=>{transaction.oncomplete=()=>resolve();transaction.onabort=()=>reject(transaction.error??new BrowserStoreErrorV1("failed"));});
   committed.catch(()=>undefined);
   const store=(set:RecordSetV1):IDBObjectStore=>transaction.objectStore(set);
   let result:T;
   try{
    result=await body({
     get:(set,key)=>settled(store(set).get([...key])),
     list:async(set,prefix)=>{const [found,values]=await Promise.all([settled(store(set).getAllKeys(keys(prefix))),settled(store(set).getAll(keys(prefix)))]);return found.map((key,index)=>({key:key as unknown as RecordKeyV1,value:values[index]}));},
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
