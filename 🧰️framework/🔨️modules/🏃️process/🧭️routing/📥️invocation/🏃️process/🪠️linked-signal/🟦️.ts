/** 🪠️ Links several signals into one that aborts with the first source's reason and can be released. `AbortSignal.any` keeps every dependent alive for as long as a source lives, so a long-lived parent signal grows without bound under many short controls (measured about 1.1 KB per call under the pinned Bun); releasing removes every listener from the sources.
 * @see ./🧪️tests/🟦️.ts */
export function linkSignalsV1(sources:readonly AbortSignal[]):Readonly<{signal:AbortSignal;release:()=>void}>{
 const controller=new AbortController(),listeners:Array<readonly[AbortSignal,()=>void]>=[];
 const release=():void=>{for(const[source,listener]of listeners.splice(0))source.removeEventListener("abort",listener);};
 const aborted=sources.find(source=>source.aborted);
 if(aborted)controller.abort(aborted.reason);
 else for(const source of sources){const listener=():void=>{release();controller.abort(source.reason);};source.addEventListener("abort",listener,{once:true});listeners.push([source,listener]);}
 return Object.freeze({signal:controller.signal,release});
}
