import { expect,test } from "bun:test";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { createShellStoreV1,initialShellState } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🕹️shell-store/🟦️.ts";

const source="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🎯️dispatch-target-and-view-state/🟦️.ts";
const draft=await readFile(new URL("./🗑️generated/sheet-draft-0830.json",import.meta.url));
if(Bun.SHA256.hash(draft,"hex")!=="0392cf4a9d19678eb48295d75e46052aad03a6948d5b7d5ed8acd37458fb4217")throw Error("Sheet dispatch draft differs from its reviewed digest");
const item=(JSON.parse(draft.toString("utf8")).changes as {path:string;after:string}[]).find(row=>row.path===source);
if(!item)throw Error("The release draft has no normalized Sheet dispatch");
const escrow=await readFile(new URL("./🗑️generated/sheet-objects/"+item.after,import.meta.url));
if(Bun.SHA256.hash(escrow,"hex")!==item.after)throw Error("Normalized Sheet dispatch differs from its reviewed object");
Bun.plugin({name:"bim-release-sheet-projection",setup(build){
 build.onLoad({filter:/🎯️dispatch-target-and-view-state[\\/]🟦️\.ts$/u},({path})=>{
  if(resolve(path)===resolve(source))return {contents:escrow.toString("utf8"),loader:"ts"};
 });
}});
const { buildDispatchViewState }=await import(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🎯️dispatch-target-and-view-state/🟦️.ts",import.meta.url).href) as typeof import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🎯️dispatch-target-and-view-state/🟦️.ts");

test("the release dispatcher uses current host focus for same-ID reopen without exporting foreign focus",()=>{
 const store=createShellStoreV1(initialShellState({plugins:[],locale:"en",storage:{get:()=>null,set:()=>{},remove:()=>{}} as never}));
 for(const id of ["a::alternate","b::plan","a::plan","a::sheet"])store.dispatch({type:"SET_ACTIVE_WINDOW_ID",value:id});
 const windows=[{id:"plan",windowKindId:"plan",bodyKey:"plan"},{id:"alternate",windowKindId:"plan",bodyKey:"plan"},{id:"sheet",windowKindId:"sheet",bodyKey:"sheet"},{id:"closed",windowKindId:"plan",bodyKey:"plan"}];
 const mounted=new Set(["a::plan","a::alternate","a::sheet","b::plan"]);
 const projection=()=>buildDispatchViewState({
  extraWindowInstancesRef:{current:[]},applyLeftoverInteractionView:()=>{},uiLocale:"en",uiTerminology:"native",
  identityRef:{current:null},activeUtilityByWindowIdRef:{current:{}},activeWindowIdRef:{current:"a::sheet"},
  recentWindowIds:store.ref.current.layout.recentWindowIds,mountedWindowIds:mounted,hostWindowId:"a::sheet",
  targetSpawnedId:"a",targetSession:{app:{windowKinds:[]},viewState:{}},action:{action:"place"},spawnedWindows:windows,
 } as unknown as Parameters<typeof buildDispatchViewState>[0]);
 expect(projection().baseDispatchViewState.recentWindowIds).toEqual(["sheet","plan","alternate"]);
 store.dispatch({type:"WINDOWS_RETIRED",windowIds:["a::plan"],programIds:[]});
 mounted.delete("a::plan");
 mounted.add("a::plan");
 expect(projection().baseDispatchViewState.recentWindowIds).toEqual(["sheet","alternate"]);
 expect(projection().dispatchWindowId).toBe("sheet");
 store.dispatch({type:"SET_ACTIVE_WINDOW_ID",value:"a::plan"});
 store.dispatch({type:"SET_ACTIVE_WINDOW_ID",value:"a::sheet"});
 expect(projection().baseDispatchViewState.recentWindowIds).toEqual(["sheet","plan","alternate"]);
});
