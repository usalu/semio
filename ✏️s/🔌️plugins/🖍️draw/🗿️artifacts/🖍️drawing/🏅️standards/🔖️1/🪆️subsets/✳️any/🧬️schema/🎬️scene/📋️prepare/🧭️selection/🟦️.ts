/** 🎯️ Bound selected-group contribution separately from locked leaf picking. */
import { validateSceneSourceAddress } from "../../🗺️plan-model/🟦️.ts";
export interface SceneSelectionRelation{pickable:boolean;boundsSelection:number|null;}
/** 🧭️ Preserve the outermost unlocked selected prefix through ordinary groups. */
export function sceneSelectionRelation(sourcePath:readonly number[],lockedAncestors:number,selectedPaths:readonly(readonly number[])[]):SceneSelectionRelation{
 validateSceneSourceAddress({sourcePath,lockedAncestors});
 let boundsSelection:number|null=null,depth=33;
 for(let index=0;index<selectedPaths.length;index++){
  const selected=selectedPaths[index]!;validateSceneSourceAddress({sourcePath:selected,lockedAncestors:0});
  if(selected.length<depth&&selected.length<=sourcePath.length&&lockedAncestors%2**selected.length===0&&selected.every((value,at)=>value===sourcePath[at])){boundsSelection=index;depth=selected.length;}
 }
 return{pickable:lockedAncestors===0,boundsSelection};
}
/** 🪜️ The selected addresses, keyed by their joined steps, that are a prefix of `sourcePath`, outermost first. */
export function selectedPrefixes(selected:ReadonlySet<string>,sourcePath:readonly number[]):number[][]{
 const prefixes:number[][]=[];
 for(let length=1;length<=sourcePath.length;length++){const prefix=sourcePath.slice(0,length);if(selected.has(prefix.join()))prefixes.push(prefix);}
 return prefixes;
}
