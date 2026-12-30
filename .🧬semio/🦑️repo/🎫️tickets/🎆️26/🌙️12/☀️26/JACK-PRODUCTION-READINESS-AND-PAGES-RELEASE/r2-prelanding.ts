/** 🧭 Joins native and managed custody, aborting and settling the sibling on any failure. */
export async function awaitR2PrelandingV1<T>(controller:AbortController,native:()=>Promise<unknown>,managed:()=>Promise<T>):Promise<T>{
 const tasks=[Promise.resolve().then(native),Promise.resolve().then(managed)] as const;
 try{const [,result]=await Promise.all(tasks);controller.signal.throwIfAborted();return result}
 catch(error){controller.abort();await Promise.allSettled(tasks);throw error}
}
