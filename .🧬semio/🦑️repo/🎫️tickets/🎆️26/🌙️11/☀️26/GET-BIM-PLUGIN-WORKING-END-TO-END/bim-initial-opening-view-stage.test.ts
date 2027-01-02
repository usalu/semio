import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import schema from "./bim-initial-opening-view.schema.json";
import vectors from "./bim-initial-opening-view.vectors.json";
test("initial publication is one-shot and tied to the exact opening",async()=>{
 expect(new Ajv().compile(schema)(vectors)).toBe(true);
 const dir=new URL("./🗑️generated/bim-initial-opening-view-stage/",import.meta.url),r=JSON.parse(readFileSync(new URL("review.json",dir),"utf8")),row=r.changes[0],source=readFileSync(new URL(row.after,dir),"utf8");
 expect(Bun.SHA256.hash(source,"hex")).toBe(row.after);
 const module=await import("data:text/javascript;base64,"+Buffer.from(new Bun.Transpiler({loader:"ts"}).transformSync(source)).toString("base64"));
 using db=new Database(":memory:");
 for(const v of vectors.cases){
  const app={id:"editor"},plugin={pluginId:"bim"},session={pluginId:"bim",instanceId:3,app,viewState:{id:1}},worker={},entry={session,plugin,clientInstanceId:"client",scope:{spaceId:"s",documentId:"doc"},cancel:new AbortController()},request={kind:"open",clientInstanceId:"client",documentId:"doc"},openings={current:new Map([["key",entry]])},workerRef={current:worker},refs={current:(s:any)=>s.viewState},events:string[]=[];let current=true;
  const resolve=(s:any)=>{switch(v.change){case "entry":openings.current.set("key",{...entry});break;case "session":entry.session={...session};break;case "scope":entry.scope.documentId="other";break;case "worker":workerRef.current={};break;case "cancel":entry.cancel.abort();break;case "current":current=false;break;case "resolver":refs.current=()=>({});break;}return s.viewState};
  refs.current=resolve;
  const input={runtimeKey:"key",entry,request,worker,target:session,openingsRef:openings,workerRef,resolverRef:refs,resolveView:resolve,current:()=>current};
  const open=()=>{events.push("open");if(v.change==="after-open")openings.current.delete("key")},view=()=>events.push("view");
  if(v.change==="retry")expect(module.publishInitialOpeningViewV1(input,open,view)).toBe(true);
  const actual=module.publishInitialOpeningViewV1(input,open,view);
  const sql=db.query("select ?1 = 0 as ok").get(v.change==="none"?0:1) as {ok:number};
  expect(actual,v.name).toBe(v.expected);expect(actual,v.name).toBe(sql.ok===1);
  if(v.change==="none")expect(events).toEqual(["open","view"]);
  if(v.change==="after-open")expect(events).toEqual(["open"]);
 }
});
