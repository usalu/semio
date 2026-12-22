/** 📣️ Publishes the import being entered on the existing worker progress channel. */
export async function sliceBootImportV1<T>(port:{postMessage:(event:{type:"progress";phase:string;done:number;total:number})=>void},module:string,load:()=>Promise<T>):Promise<T>{
 port.postMessage({type:"progress",phase:"worker boot "+module,done:0,total:0});
 await new Promise<void>(resolve=>setImmediate(resolve));
 return load();
}

/** 🔎️ Enables an available probe or reports its absence without affecting the worker. */
export function enableSliceResolverProbeV1(probe:{enable():void;disable():void}|undefined,enabled:boolean,write:(line:string)=>void):void{
 if(probe){probe.enable();return;}if(!enabled)return;
 try{write("[graph-resolver] "+JSON.stringify({version:1,sequence:0,operation:"activation",phase:"unavailable",identity:"000000000000"})+"\n");}catch{}
}
