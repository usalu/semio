import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import {expect,test} from "bun:test";
import Ajv from "ajv";
import ts from "typescript";
import {createOpeningStateV1} from "../../../🏛️ShellHost/🔀️document-switch/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "./🧬️.json" with {type:"json"};

test("an unattached applied replacement retires its opening without a watcher",async()=>{
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 const path=new URL("../../🪝️shell/🟦️.tsx",import.meta.url),file=ts.createSourceFile(path.pathname,readFileSync(path,"utf8"),ts.ScriptTarget.Latest,true,ts.ScriptKind.TSX);
 const found=new Map<string,ts.FunctionDeclaration>();const walk=(node:ts.Node):void=>{if(ts.isFunctionDeclaration(node)&&node.name&&["replaceBrowserDocumentV1","replaceShownDocumentV1"].includes(node.name.text))found.set(node.name.text,node);ts.forEachChild(node,walk)};walk(file);
 expect(found.size).toBe(2);
 const source=ts.transpileModule(`let replacing=Promise.resolve();\n${found.get("replaceBrowserDocumentV1")!.getText(file)}\n${found.get("replaceShownDocumentV1")!.getText(file)}`,{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None}}).outputText;
 const db=new Database(":memory:");
 try{for(const row of fixture.cases){
  const opening=createOpeningStateV1();let watchers=0;
  const handle={pluginId:"nest",readAppDocumentIdentity:async()=>({parent_document_id:"doc"}),readAppDocumentArchive:async()=>({})};
  const app={io:{artifactSchema:"nest"}},host=row.attached?{primaryApp:()=>app,instance:()=>1,close:()=>{},attach:()=>{}}:null;
  const active=row.attached?{handle,instanceId:1,role:"editor",receipt:{}}:null;
  const ports={openingStateV1:opening,host,state:{activeId:row.attached?"key":null},active,encodeDocumentArchiveBytes:()=>new Uint8Array([1]),browserSession:async()=>({store:{}}),storageLimitV1:{storable:()=>true},storePresentV1:async()=>{},attachBrowserProgramV1:async()=>({}),reopen:()=>{},keepInBrowserV1:async()=>({}),shown:()=>{},watchLaterOpeningV1:()=>{watchers++},renewSignsV1:()=>({}),openingFaultV1:()=>null,START_WATCH_V1:{switchCalm:1}};
  const run=new Function(...Object.keys(ports),`${source}\nreturn replaceBrowserDocumentV1;`)(...Object.values(ports)) as (name:string,load:()=>Promise<string>,applied:(result:string)=>boolean)=>Promise<string>;
  const load=async()=>{if(row.result==="error")throw Error("load failed");return row.result};
  if(row.result==="error")await expect(run("example",load,value=>value==="applied"),row.id).rejects.toThrow("load failed");else expect(await run("example",load,value=>value==="applied"),row.id).toBe(row.result);
  const oracle=db.query<{opening:number;watchers:number},[number,string]>("select (?1=1 and ?2='applied') opening, (?1=1 and ?2='applied') watchers").get(Number(row.attached),row.result)!;
  expect([opening.active(),watchers],row.id).toEqual([row.opening,row.watchers]);expect([Number(opening.active()),watchers],row.id).toEqual([oracle.opening,oracle.watchers]);
 }}finally{db.close();}
});
