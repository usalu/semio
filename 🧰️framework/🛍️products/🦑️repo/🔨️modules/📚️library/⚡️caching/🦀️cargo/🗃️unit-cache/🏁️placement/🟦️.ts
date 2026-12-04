/** 🏁️ Formats one bounded placement outcome for a final candidate without exposing paths or input text. */
export function finalPlacementLineV1(value:Readonly<{mode:string;primary:boolean;linked:boolean;finalTarget:boolean;crate:string;target:string;event:string}>):string|undefined{
 if(value.mode!=="finals"||!value.primary&&!value.finalTarget)return undefined;
 const bounded=(text:string)=>text.replace(/[^a-zA-Z0-9._:+-]/gu,"_").slice(0,80);
 return "[unit-cache] final-placement "+JSON.stringify({crate:bounded(value.crate),target:bounded(value.target),primary:value.primary,linked:value.linked,finalTarget:value.finalTarget,outcome:bounded(value.event)});
}
