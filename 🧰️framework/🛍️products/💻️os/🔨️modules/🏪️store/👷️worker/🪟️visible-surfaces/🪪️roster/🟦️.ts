import type {ResolvedPluginViewState} from "@semio-tech/framework-manifest";

/** 🪟️ A host-view projection is data about a roster, not a painted-window grant. */
export type BrowserActorWindowRosterV1 = Readonly<{generation:bigint;view:ResolvedPluginViewState;windows:readonly Readonly<{id:string;windowKindId:string}>[]}>;

/** 🧭️ Projects the bounded host roster against the verified app's declared window kinds. */
export function projectBrowserActorWindowRosterV1(view:ResolvedPluginViewState,kinds:ReadonlySet<string>):readonly Readonly<{id:string;windowKindId:string}>[] {
 const windows=view.windowInstances??[],ids=new Set<string>();
 if(windows.length>64)throw Error("document browser actor: window roster capacity");
 const admitted:Readonly<{id:string;windowKindId:string}>[]=[];
 for(const {id,windowKindId} of windows){
  if(!id||ids.has(id))throw Error("document browser actor: invalid host window roster");
  ids.add(id);if(kinds.has(windowKindId))admitted.push(Object.freeze({id,windowKindId}));
 }
 return Object.freeze(admitted);
}

/** 🔐️ Retains a projected roster only for the exact view still current at the end of its actor turn. */
export function retainBrowserActorWindowRosterV1(generation:bigint,view:ResolvedPluginViewState,current:ResolvedPluginViewState|null,windows:BrowserActorWindowRosterV1["windows"]):BrowserActorWindowRosterV1|null {
 return view===current?Object.freeze({generation,view,windows}):null;
}

/** 🎨️ Expands verified kinds into concrete host instances while preserving base-surface order. */
export function browserActorInstanceSurfacesV1(declared:readonly Readonly<{key:string;bodyKey:string}>[],windows:BrowserActorWindowRosterV1["windows"]):readonly Readonly<{key:string;bodyKey:string}>[] {
 const result:Readonly<{key:string;bodyKey:string}>[]=[];
 for(const {key,bodyKey} of declared)for(const window of windows.filter(row=>row.windowKindId===key).sort((a,b)=>Number(a.id!==key)-Number(b.id!==key)))result.push(Object.freeze({key:window.id,bodyKey}));
 return Object.freeze(result);
}
