import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./🌳️imported-svg.json" with {type:"json"};
import {waitImportedSvgTree} from "./🌳️imported-svg.mjs";

test("imported SVG helper checks the logical window, not mounted row count",async()=>{
 const db=new Database(":memory:"),previous=Reflect.get(globalThis,"document");
 try{for(const row of fixture.cases){let open=row.open,clicks=0;const node=(attrs:Record<string,string>)=>({getAttribute:(name:string)=>attrs[name]??null}),root={getAttribute:(name:string)=>name==="aria-expanded"?String(open):null},panelDocument={querySelector:(selector:string)=>selector.includes("data-tree-window-key")?node({"data-tree-window-total":String(row.total)}):selector.includes("svg.0")?node({"aria-setsize":String(row.setSize)}):root};Reflect.set(globalThis,"document",{querySelector:()=>panelDocument});
  const child={first(){return this;},async click(){clicks++;open=true;}},group={first(){return this;},async waitFor(){},async getAttribute(){return String(open);},locator(){return child;}},panel={first(){return this;},async isVisible(){return true;},async waitFor(){},locator(selector:string){return selector.includes("svg.0")?child:group;}};
  const page={locator(){return panel;},async waitForFunction(fn:(value:number)=>boolean,count:number){if(!fn(count))throw Error("incomplete");}};const oracle=Boolean((db.query("select ?1 = ?2 and ?1 = ?3 ok").get(row.count,row.total,row.setSize) as {ok:number}).ok);expect(oracle).toBe(row.accepted);if(oracle){await expect(waitImportedSvgTree(page,row.count)).resolves.toBeDefined();expect(clicks).toBe(row.open?0:1);}else await expect(waitImportedSvgTree(page,row.count)).rejects.toThrow("incomplete");
 }}finally{db.close();if(previous===undefined)Reflect.deleteProperty(globalThis,"document");else Reflect.set(globalThis,"document",previous);}
});
