import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import Ajv from "ajv";
import fixture from "./retained-source.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {captureLocalHubRetainedSourceV1} from "../🟦️.ts";
import {withRetainedLocalHubSourceV1} from "../../🏃️execution/🟦️.ts";

test("a copied source path or forged host cannot borrow retained authority",()=>{
 let called=false;expect(()=>withRetainedLocalHubSourceV1({root:"cut",digest:"a".repeat(64)} as never,{} as never,async()=>{called=true;})).toThrow("Actual live local Hub Host required");expect(called).toBe(false);
});

test("retained source identity has the same closed schema as the independent validator",()=>{
 const validate=new Ajv({strict:true}).compile(schema.definitions.RetainedSource),base={root:"/source",digest:"a".repeat(64)};
 for(const [value,accepted] of [[base,true],[{...base,digest:"A".repeat(64)},false],[{...base,root:""},false],[{...base,extra:true},false]] as const){expect(validate(value)).toBe(accepted);if(accepted)expect(captureLocalHubRetainedSourceV1(value)).toEqual(value);else expect(()=>captureLocalHubRetainedSourceV1(value)).toThrow();}
});

test("retained Hub source stays bound to its live host and receipt",async()=>{
 const text=readFileSync(new URL("../../🏃️execution/🟦️.ts",import.meta.url),"utf8"),ast=ts.createSourceFile("hub.ts",text,ts.ScriptTarget.Latest,true),fn=ast.statements.find(x=>ts.isFunctionDeclaration(x)&&x.name?.text==="withRetainedLocalHubSourceV1");
 expect(fn).toBeDefined();const code=ts.transpileModule(fn!.getText(ast),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext}}).outputText.replaceAll("export ",""),db=new Database(":memory:");
 try{for(const row of fixture.cases){const invocation={},other={},source=Object.freeze({root:"cut",digest:"a"}),scope={facts:{invocation,workspace:"workspace"},retainedSource:row.source?source:undefined},control={},host={},calls:string[]=[];let reads=0;
  const ports={requireLocalHubHostV1:()=>scope,withLocalHubHostTaskV1:async(_:unknown,__:unknown,body:(value:unknown)=>Promise<unknown>)=>body({invocation:row.invocation==="same"?invocation:other,control}),requireCheckoutSnapshotRootV1:async()=>({digest:++reads===1?row.before:row.after}),checkResourceLeaseControl:()=>{}};
  const run=new Function(...Object.keys(ports),code+";return withRetainedLocalHubSourceV1;")(...Object.values(ports));
  const accept=Boolean(db.query("select ? and ? = 'same' and ? = 'a' and ? = 'a'").values(Number(row.source),row.invocation,row.before,row.after)[0]![0]);expect(accept).toBe(row.accept);
  const action=run(host,control,async(value:unknown)=>{calls.push("body");expect(value).toEqual(source);});if(accept)await expect(action).resolves.toBeUndefined();else await expect(action).rejects.toThrow();
  expect(calls.length).toBe(row.id==="changed-receipt"||accept?1:0);
 }}finally{db.close();}
});

test("the retained candidate borrows the same source and isolated backend while its parent remains enrolled",async()=>{
 const text=readFileSync(new URL("../../🏃️execution/🟦️.ts",import.meta.url),"utf8"),ast=ts.createSourceFile("hub.ts",text,ts.ScriptTarget.Latest,true),fn=ast.statements.find(x=>ts.isFunctionDeclaration(x)&&x.name?.text==="withRetainedLocalHubHostCandidateV1");if(!fn)throw Error("Retained candidate owner absent");
 const code=ts.transpileModule(fn.getText(ast),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext}}).outputText.replaceAll("export ",""),parent={},control={},source={root:"cut",digest:"a"},invocation={},events:string[]=[];
 const ports={requireLocalHubHostV1:()=>({isolatedBackend:"sqlite"}),withRetainedLocalHubSourceV1:async(_:unknown,__:unknown,body:Function)=>{events.push("source-open");try{return await body(source);}finally{events.push("source-close");}},withLocalHubHostTaskV1:async(_:unknown,__:unknown,body:Function)=>body({invocation,control,binaryPath:"binary",environment:{}}),withLocalHubHostStorageV1:async(...args:any[])=>{expect(args[6]).toBe(source);expect(args[7]).toBe("sqlite");events.push("candidate");return args[5]({},{});}};
 const run=new Function(...Object.keys(ports),code+";return withRetainedLocalHubHostCandidateV1;")(...Object.values(ports));await run(parent,control,async()=>events.push("body"));expect(events).toEqual(["source-open","candidate","body","source-close"]);
});
