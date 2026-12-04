/** ⏱️ Keeps preparation and browser execution separately bounded under the same Original. */
export function cadBrowserPhasesV1(original:AbortSignal,preparationMs:number,executionMs:number){
 if(!Number.isSafeInteger(preparationMs)||preparationMs<1||!Number.isSafeInteger(executionMs)||executionMs<1)throw Error("Positive CAD phase budgets required");
 const preparation=new AbortController(),execution=new AbortController(),preparationSignal=AbortSignal.any([original,preparation.signal]);let timer:ReturnType<typeof setTimeout>|undefined=setTimeout(()=>preparation.abort(Error("CAD browser preparation deadline exhausted")),preparationMs),started=false;
 return {preparation:preparationSignal,beginExecution:()=>{preparationSignal.throwIfAborted();if(started)throw Error("CAD execution already started");started=true;clearTimeout(timer);const signal=AbortSignal.any([original,execution.signal]);timer=setTimeout(()=>execution.abort(Error("CAD browser execution deadline exhausted")),executionMs);return signal;},dispose:()=>{if(timer!==undefined)clearTimeout(timer);timer=undefined;}};
}
