import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
import {selectBrowserToolsV1, runBrowserToolPlanV1,runNativeBrowserToolPublicationV1,browserToolDeliveriesV1} from "../🟦️.ts";

test("only finite registered engine selections are admitted",()=>{
 const rows=browserToolDeliveriesV1("/products","release"),validate=new Ajv().compile(schema),db=new Database(":memory:");
 try{for(const row of fixture.cases){const known=db.query("select count(*)=0 ok from json_each(?1) where value not in (select value from json_each(?2))").get(JSON.stringify(row.engines),JSON.stringify([...rows.map(row=>row.id), "fonts"])) as {ok:number};const expected=validate(row.engines)&&Boolean(known.ok);expect(expected).toBe(row.accept);if(expected)expect(selectBrowserToolsV1(row.engines,rows).map(row=>row.id)).toEqual(row.selected ?? row.engines);else expect(()=>selectBrowserToolsV1(row.engines,rows)).toThrow();}}finally{db.close();}
});

test("the fonts-only plan skips Wasm engine preparation", async () => {
 const rows=selectBrowserToolsV1(["fonts"],browserToolDeliveriesV1("/products","release")),events:string[]=[];
 await runBrowserToolPlanV1(rows,{
  signal:new AbortController().signal,
  prepare:async()=>{events.push("prepare");},
  produce:async row=>{events.push(row.id);},
  fonts:async()=>{events.push("fonts");},
 });
 expect(events).toEqual(fixture.fontsOnlyOrder);
});

test("the plan produces every selected engine and fonts, and respects cancellation",async()=>{
 const events:string[]=[],rows=[{id:"surface"},{id:"graph"}],controller=new AbortController();
 await runBrowserToolPlanV1(rows,{signal:controller.signal,prepare:async()=>{events.push("prepare")},produce:async row=>{events.push(row.id)},fonts:async()=>{events.push("fonts")}});
 expect(events).toEqual(["prepare","surface","graph","fonts"]);
 controller.abort();await expect(runBrowserToolPlanV1(rows,{signal:controller.signal,prepare:async()=>{},produce:async()=>{},fonts:async()=>{}})).rejects.toThrow();
});

 test("producer failures and mid-flight cancellation stop later work",async()=>{
 const events:string[]=[],rows=[{id:"surface"},{id:"graph"}],controller=new AbortController();
 await expect(runBrowserToolPlanV1(rows,{signal:controller.signal,prepare:async()=>{events.push("prepare")},produce:async row=>{events.push(row.id);throw Error("producer failed")},fonts:async()=>{events.push("fonts")}})).rejects.toThrow("producer failed");
 expect(events).toEqual(["prepare","surface"]);events.length=0;
 await expect(runBrowserToolPlanV1(rows,{signal:controller.signal,prepare:async()=>{events.push("prepare")},produce:async row=>{events.push(row.id);controller.abort()},fonts:async()=>{events.push("fonts")}})).rejects.toThrow();
 expect(events).toEqual(["prepare","surface"]);
});

test("native producer proof remains in its exact engine or font scope",async()=>{
 const events:string[]=[],controller=new AbortController(),proof=Object.freeze({}),db=new Database(":memory:"),collector={produce:async(outputs:readonly {path:string;owner:string}[],body:(report:(value:unknown)=>Promise<void>)=>Promise<void>)=>{events.push(outputs[0]!.owner);await body(async value=>{expect(value).toBe(proof);events.push(outputs[0]!.owner+"-proof")})},use:async()=>{throw Error("not used")},useSubset:async()=>{throw Error("not used")}};
 try{await runBrowserToolPlanV1([{id:"surface"}],{signal:controller.signal,prepare:async()=>{events.push("prepare")},produce:async()=>runNativeBrowserToolPublicationV1(collector,[{path:"/surface",owner:"surface"}],async report=>report!({} as never,proof as never)),fonts:async()=>runNativeBrowserToolPublicationV1(collector,[{path:"/fonts",owner:"fonts"}],async report=>report!({} as never,proof as never))});expect(events).toEqual(fixture.nativeOrder);const row=db.query("select json_group_array(value) value from json_each(?1)").get(JSON.stringify(events)) as {value:string};expect(JSON.parse(row.value)).toEqual(fixture.nativeOrder)}finally{db.close()}
});
