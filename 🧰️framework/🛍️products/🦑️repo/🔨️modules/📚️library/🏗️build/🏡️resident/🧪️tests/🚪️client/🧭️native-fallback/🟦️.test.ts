import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import fixture from "./🔣️.json" with {type:"json"};
import catalog from "../../../../⚙️operations/🔣️catalog.json" with {type:"json"};
import {runHostCommandV1} from "../../../⌨️command/🌐️host/🟨️.mjs";

test("service start uses issued TS fallback; status keeps its native route",()=>{
 const db=new Database(":memory:");
 try {
  const operation=catalog.operations.find(row=>row.name===fixture.operation)!;
  const handlers=db.query("select value from json_each(?1) order by key").all(JSON.stringify(operation.nativeHandlers)) as {value:string}[];
  expect(handlers.map(row=>row.value)).toEqual(fixture.handlers);
  const status=readFileSync(new URL("../../../🚪️client/🩺️status/🦀️.rs",import.meta.url),"utf8");
  for(const row of fixture.cases){
   const native=db.query("select json_extract(?1,'$[2]')='status' native").get(JSON.stringify(row.args)) as {native:number};
   expect(Boolean(native.native),row.id).toBe(row.native);
  }
  expect(status).toContain('["service", "host", "status"]');
  const source=readFileSync(new URL("../../../../⌨️command/🌐️host/🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("host.ts",source,ts.ScriptTarget.Latest,true);
  let passed=false;
  const walk=(node:ts.Node)=>{if(ts.isPropertyAssignment(node)&&node.name.getText(tree)==="signal"&&node.initializer.getText(tree)==="phaseControl.signal"&&node.parent.getText(tree).includes("runForeground"))passed=true;ts.forEachChild(node,walk);};
  walk(tree);expect(passed).toBe(true);
 } finally {db.close();}
});

test("the ordinary start owner forwards its cancellation signal to the custody connector",async()=>{
 const signal=new AbortController().signal,identity={root:"/work",state:"state",tag:"tag",endpoint:"/sock"},status={t:"service-status",id:1,instance:"instance",pid:42,implementation:"impl",identity:{...identity,implementation:"impl"},workspaces:[],rssMb:10};let seen=false;
 const code=await runHostCommandV1({args:["start"],languages:["en"],implementation:"impl",cwd:"/work",command:["repo"],signal,services:()=>[],probe:async()=>({state:"ready"}),spawn:()=>()=>{},requestStatus:async()=>status,connect:async(input:any)=>{seen=input.signal===signal;await input.confirm({runtime:{identity,tag:identity.tag,endpoint:identity.endpoint}});return{socket:{destroy(){}}};},stdout:{write(){}},stderr:{write(){}}});
 expect(code).toBe(0);expect(seen).toBe(true);
});
