/** 🪪 Ticket-only correlated session bridge with no external runtime dependencies. */
type Target=Readonly<{product:bigint;relation:bigint;set:bigint;property:bigint}>;
type Endpoint=Readonly<{generation:()=>object;invoke:(request:unknown,signal:AbortSignal)=>Promise<any>;record:(command:unknown,state:any)=>void;retire:()=>void}>;
type Held={token:string;generation:object;target:Target;checked?:string};
const ids=(x:Target)=>[x.product,x.relation,x.set,x.property].every(id=>typeof id==="bigint"&&id>0n&&id<=18446744073709551615n)&&new Set([x.product,x.relation,x.set,x.property]).size===4;
const closed=(value:unknown,keys:string[])=>!!value&&typeof value==="object"&&!Array.isArray(value)&&Object.getPrototypeOf(value)===Object.prototype&&Object.keys(value).sort().join()===keys.sort().join();
const matches=(a:Target,b:any)=>!!b&&a.product===b.product&&a.relation===b.relation&&a.set===b.set&&a.property===b.property;

/** 🧭 Correlates opaque in-process handles with one session generation. */
export function createLabelSessionV1(endpoint:Endpoint){
 const handles=new Map<object,Held>();let serial=0,busy=false;
 const run=async<T>(signal:AbortSignal,task:()=>Promise<T>):Promise<T>=>{signal.throwIfAborted();if(busy)throw Error("ifc.label.session-busy");busy=true;try{return await task()}finally{busy=false}};
 const requestId=()=>{if(serial>=Number.MAX_SAFE_INTEGER)throw Error("ifc.label.sequence");return "held-"+(++serial)};
 const held=(handle:object)=>{const entry=handles.get(handle);if(!entry||entry.generation!==endpoint.generation())throw Error("ifc.label.session-retired");return entry};
 const reply=async(request:any,generation:object,signal:AbortSignal)=>{const r=await endpoint.invoke(request,signal);signal.throwIfAborted();if(generation!==endpoint.generation())throw Error("ifc.label.session-retired");if(r?.kind==="error")throw Error(r.message||"ifc.label.worker");if(!r||r.requestId!==request.requestId)throw Error("ifc.label.reply");return r};
 return {
  invalidate(){handles.clear()},
  hold(revision:string,input:Target,signal:AbortSignal){return run(signal,async()=>{
   const address={...input};if(handles.size>=8)throw Error("ifc.label.session-capacity");if(!revision||!ids(address))throw Error("ifc.label.input");
   const generation=endpoint.generation(),request={kind:"held-label-hold",revision,requestId:requestId(),...address};
   try{const r=await reply(request,generation,signal);
   if(!closed(r,["kind","requestId","revision","token","product","relation","set","property"])||r.kind!=="held-label-held"||r.revision!==revision||!matches(address,r)||typeof r.token!=="string"||!/^[0-9a-f-]{36}$/.test(r.token)){throw Error("ifc.label.reply")}
   const handle=Object.freeze({});handles.set(handle,{token:r.token,generation,target:address});return handle;
   }catch(error){endpoint.retire();throw error}
  })},
  recheck(handle:object,revision:string,signal:AbortSignal){return run(signal,async()=>{
   const entry=held(handle),request={kind:"held-label-recheck",revision,requestId:requestId(),token:entry.token};
   try{const r=await reply(request,entry.generation,signal);
   if(!closed(r,["kind","requestId","revision","product","relation","set","property","raw","type","unit","value"])||r.kind!=="held-label-checked"||r.revision!==revision||!matches(entry.target,r)||r.type!=="IFCLABEL"||r.unit!=="absent"||typeof r.raw!=="string"||!r.raw||r.raw.length>8192||new TextEncoder().encode(r.raw).length>8192||typeof r.value!=="string"||r.value.length>32767){throw Error("ifc.label.reply")}
   entry.checked=revision;return Object.freeze({revision,value:r.value});
   }catch(error){endpoint.retire();throw error}
  })},
  apply(handle:object,revision:string,value:string,signal:AbortSignal){return run(signal,async()=>{
   const entry=held(handle);if(entry.checked!==revision)throw Error("ifc.label.recheck-required");if(typeof value!=="string"||!value.isWellFormed()||value.length>32767)throw Error("ifc.label.input");
   const request={kind:"held-label-apply",revision,requestId:requestId(),token:entry.token,value};
   try{
    const r=await reply(request,entry.generation,signal),c=r.change,s=r.state;
    if(!closed(r,["kind","requestId","change","state"])||!closed(c,["kind","id","product","relation","set","property","slot","value"])||!closed(s,["revision","canUndo","canRedo"])||r.kind!=="held-label-edited"||!matches(entry.target,c)||c?.kind!=="property"||c.id!==entry.target.property||c.value!==value||!Number.isSafeInteger(c.slot)||c.slot<0||typeof s?.revision!=="string"||!s.revision||s.revision===revision||typeof s.canUndo!=="boolean"||typeof s.canRedo!=="boolean")throw Error("ifc.label.reply");
    endpoint.record({kind:"setPrivateLabel",...entry.target,value},s);
    signal.throwIfAborted();if(entry.generation!==endpoint.generation())throw Error("ifc.label.session-retired");
    handles.delete(handle);return c;
   }catch(error){handles.delete(handle);endpoint.retire();throw error}
  })},
  release(handle:object,revision:string,signal:AbortSignal){return run(signal,async()=>{
   const entry=held(handle),request={kind:"held-label-release",revision,requestId:requestId(),token:entry.token};handles.delete(handle);
   try{const r=await reply(request,entry.generation,signal);
   if(!closed(r,["kind","requestId","revision"])||r.kind!=="held-label-released"||r.revision!==revision){throw Error("ifc.label.reply")}
   }catch(error){endpoint.retire();throw error}
  })}
 };
}
