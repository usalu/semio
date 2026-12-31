/** 🔬 Runs the pinned WebIFC parser in a terminable worker behind the neutral oracle. */
import type {NativeSourceOracleV1} from "./native-source-witness";

export function createWebIfcOracleV1():NativeSourceOracleV1 {
  return {inspect(bytes,expected,signal){
    signal.throwIfAborted();
    return new Promise((resolve,reject)=>{
      const worker=new Worker(new URL("./native-source-webifc-worker.ts",import.meta.url));
      let done=false;
      const finish=(error?:unknown,value?:any)=>{if(done)return;done=true;signal.removeEventListener("abort",abort);worker.terminate();if(error)reject(error);else resolve(value)};
      const abort=()=>finish(signal.reason);
      signal.addEventListener("abort",abort,{once:true});
      worker.onmessage=event=>event.data?.error?finish(Error(event.data.error)):finish(undefined,event.data);
      worker.onerror=event=>finish(Error(event.message));
      if(signal.aborted) abort();
      else worker.postMessage({bytes,expected});
    });
  }};
}
