import { expect,test } from "bun:test";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { createShellStoreV1,initialShellState } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🕹️shell-store/🟦️.ts";
import { selectRecentWindowIdV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🕹️shell-store/🎯️window-focus/🟦️.ts";

const make=()=>createShellStoreV1(initialShellState({plugins:[],locale:"en",storage:{get:()=>null,set:()=>{},remove:()=>{}} as never}));
const session=(instanceId:number)=>({pluginId:"bim",instanceId,app:{id:"model"},viewState:{}} as never);
const plan=(id:string)=>({id,windowKindId:"plan"});

test("the seven landed integration sources match their reviewed bytes and transpile",async()=>{
 const receipt=await readFile(new URL("./🗑️generated/bim-shell-sync-live-1608.json",import.meta.url));
 expect(Bun.SHA256.hash(receipt,"hex")).toBe("38916609d37c6d70e36a0d9aa5f359b63d834767cd06cc9a36f5823447b5627e");
 const rows=JSON.parse(receipt.toString("utf8")) as {path:string;after:string}[];
 expect(rows).toHaveLength(7);
 for(const item of rows){
  const path=resolve(item.path),source=await readFile(path,"utf8");
  expect(Bun.SHA256.hash(source,"hex")).toBe(item.after);
  expect(new Bun.Transpiler({loader:path.endsWith(".tsx")?"tsx":"ts"}).transformSync(source)).toBeTruthy();
 }
});

test("the live production store forgets a reopened window until genuine refocus",()=>{
 const store=make(), ref=store.ref, roster=[plan("plan-a"),plan("plan-b")];
 store.dispatch({type:"SET_SESSION",value:session(1)});
 for(const id of ["child::plan","plan-b","plan-a","sheet"])store.dispatch({type:"SET_ACTIVE_WINDOW_ID",value:id});
 const visibleAtClose=store.getSnapshot();
 store.dispatch({type:"WINDOWS_RETIRED",windowIds:["plan-a"],programIds:[]});
 expect(visibleAtClose.layout.recentWindowIds).toContain("plan-a");
 expect(selectRecentWindowIdV1(ref.current.layout.recentWindowIds,roster,"plan")).toBe("plan-b");
 expect(ref.current.layout.recentWindowIds).toContain("child::plan");
 store.dispatch({type:"SET_ACTIVE_WINDOW_ID",value:"plan-a"});
 expect(selectRecentWindowIdV1(ref.current.layout.recentWindowIds,roster,"plan")).toBe("plan-a");
 store.dispatch({type:"SET_SESSION",value:session(2)});
 expect(ref.current.layout.recentWindowIds).toEqual(["child::plan"]);
});

test("the live store reduces updater actions once and publishes the latest nested state",()=>{
 const store=make(),seen:string[]=[];
 let updates=0,nested=false;
 const unsubscribe=store.subscribe(()=>{
  seen.push(store.ref.current.layout.activeWindowId ?? "");
  if(!nested){nested=true;store.dispatch({type:"SET_ACTIVE_WINDOW_ID",value:"sheet"});}
 });
 store.dispatch({type:"SET_ACTIVE_WINDOW_ID",value:(previous)=>{updates++;return previous==="plan"?"other":"plan";}});
 expect(updates).toBe(1);
 expect(seen).toEqual(["plan","sheet"]);
 expect(store.ref.current).toBe(store.getSnapshot());
 unsubscribe();
 store.dispatch({type:"SET_ACTIVE_WINDOW_ID",value:"plan"});
 expect(seen).toEqual(["plan","sheet"]);
});
