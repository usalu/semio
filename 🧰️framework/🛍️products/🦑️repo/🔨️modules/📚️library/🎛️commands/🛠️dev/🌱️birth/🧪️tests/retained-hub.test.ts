import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import ts from "typescript";
import {Database} from "bun:sqlite";
import Ajv2020 from "ajv/dist/2020.js";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./retained-hub.json" with {type:"json"};
import {rootDevHubRequestV1} from "../🌐️hub-request/🟦️.ts";

test("the retained Hub request requires an explicit private loopback origin and exact cut selection",()=>{
 const validate=new Ajv2020({strict:true}).compile(schema.$defs.HubRequest),db=new Database(":memory:");
 try{for(const row of fixture.cases){
  const flags=row.flag==="digest"?["--source-cut="+fixture.digest]:[row.flag],request=rootDevHubRequestV1(["dev","hub",...(row.origin?[row.origin]:[]),...(row.packages?["--packages",row.packages]:[]),...flags]);
  const accepted=Boolean(db.query("select coalesce(? = 'http://127.0.0.1:8898' and ? in ('--source-cut','digest'), 0)").values(row.origin,row.flag)[0]![0]);expect(accepted).toBe(row.accept);
  expect(Boolean(request)).toBe(row.accept);
  if(request){expect(validate(request)).toBe(true);expect(request).toEqual({url:row.origin,...(row.packages?{packages:row.packages}:{}),sourceCut:true,...(row.flag==="digest"?{sourceCutDigest:fixture.digest}:{})});}
 }}finally{db.close();}
});

test("the retained Hub serves only after catalog production and publication settle",async()=>{
 const source=readFileSync("🌎️hub/🚀️local-bootstrap/👷️dev-owner/🟦️.ts","utf8");
 const tree=ts.createSourceFile("dev-owner.ts",source,ts.ScriptTarget.Latest,true);
 let serve:ts.Expression|undefined;
 const find=(node:ts.Node):void=>{
  if(ts.isVariableDeclaration(node)&&node.name.getText(tree)==="serve")serve=node.initializer;
  ts.forEachChild(node,find);
 };
 find(tree);if(!serve)throw Error("Actual development Hub serving route required");
 const code=ts.transpileModule("const launch="+serve.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const events:string[]=[],record=(event:string)=>events.push(event),control={},context={control};
 const withRetainedMaterializedTrustedCatalogBundleV1=async(_host:unknown,actual:unknown,_selection:unknown,consume:Function)=>{
  expect(actual).toBe(control);
  record("catalog-open");
  try{return await consume({}, {},async()=>{record("publish");});}finally{record("catalog-close");}
 };
 const serveQualified=async(_host:unknown,actual:unknown,phase:unknown)=>{
  expect(actual).toBe(context);
  record("serve");
  expect(phase===control).toBe(true);
 };
 const run=new Function("request","selection","withRetainedMaterializedTrustedCatalogBundleV1","serveQualified",code+";return launch;")({sourceCut:true},[],withRetainedMaterializedTrustedCatalogBundleV1,serveQualified);
 await run({},context);
 const db=new Database(":memory:");
 try{
  const result=db.query("select group_concat(value, '|') from json_each(?)").values(JSON.stringify(events))[0]![0];
  expect(result).toBe(fixture.settlement.join("|"));
 }finally{db.close();}
});
