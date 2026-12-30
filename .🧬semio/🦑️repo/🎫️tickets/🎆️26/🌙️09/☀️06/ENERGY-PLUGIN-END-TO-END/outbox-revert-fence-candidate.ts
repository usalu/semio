export type Scope = Readonly<{user:string;document:string}>;
export type Row = Readonly<{user:string;document:string;writer:string;id:string;dependencies:string[];payload:unknown;pinned:boolean;sequence?:number}>;
export const EPOCHS = "scope-epochs";
export const ENTRIES = "entries";
const key = (scope:Scope) => JSON.stringify([scope.user,scope.document]);
const req = <T>(request:IDBRequest):Promise<T> => new Promise((resolve,reject)=>{request.onsuccess=()=>resolve(request.result as T);request.onerror=()=>reject(request.error);});

async function transact<T>(db:IDBDatabase,mode:IDBTransactionMode,body:(tx:IDBTransaction)=>Promise<T>):Promise<T> {
  const tx=db.transaction([ENTRIES,EPOCHS],mode,{durability:mode==="readwrite"?"strict":"default"});
  const done=new Promise<void>((resolve,reject)=>{tx.oncomplete=()=>resolve();tx.onabort=()=>reject(tx.error??new DOMException("aborted","AbortError"));});
  void done.catch(()=>undefined);
  try {const value=await body(tx);await done;return value;} catch(error) {try{tx.abort();}catch{}await done.catch(()=>undefined);throw error;}
}

export async function capture(db:IDBDatabase,scope:Scope):Promise<number> {
  return transact(db,"readwrite",async tx=>{
    const epochs=tx.objectStore(EPOCHS),id=key(scope),found=await req<{scope:string;generation:number}|undefined>(epochs.get(id));
    if(found)return found.generation;
    await req(epochs.add({scope:id,generation:0}));return 0;
  });
}

export async function commit(db:IDBDatabase,scope:Scope,generation:number,row:Row):Promise<"written"|"duplicate"|"superseded"> {
  if(row.user!==scope.user||row.document!==scope.document||row.pinned)throw Error("candidate requires an unpinned matching row");
  return transact(db,"readwrite",async tx=>{
    const epoch=await req<{generation:number}|undefined>(tx.objectStore(EPOCHS).get(key(scope)));
    if(!epoch||epoch.generation!==generation)return "superseded";
    const entries=tx.objectStore(ENTRIES);
    if(await req<IDBValidKey|undefined>(entries.index("entry").getKey([scope.user,scope.document,row.id]))!==undefined)return "duplicate";
    await req(entries.add(row));return "written";
  });
}

export async function revert(db:IDBDatabase,scope:Scope):Promise<number> {
  return transact(db,"readwrite",async tx=>{
    const epochs=tx.objectStore(EPOCHS),id=key(scope),epoch=await req<{generation:number}|undefined>(epochs.get(id));
    if(!epoch||!Number.isSafeInteger(epoch.generation)||epoch.generation>=Number.MAX_SAFE_INTEGER)throw Error("scope epoch unavailable");
    const entries=tx.objectStore(ENTRIES),rows=await req<Row[]>(entries.index("scope").getAll([scope.user,scope.document]));
    if(rows.some(row=>row.pinned||row.sequence===undefined))throw Error("candidate cannot discard pinned or malformed rows");
    for(const row of rows)await req(entries.delete(row.sequence!));
    const generation=epoch.generation+1;await req(epochs.put({scope:id,generation}));return generation;
  });
}
