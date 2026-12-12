import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import ts from "typescript";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import rows from "./browser-retained-demand-vectors.json" with {type:"json"};
import schema from "./browser-retained-demand-vectors.schema.json" with {type:"json"};
const path="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧩️demand/🏭️producer/🟦️.ts";
function patched(){let source=readFileSync(path,"utf8");const diff=readFileSync(new URL("./browser-retained-demand.patch",import.meta.url),"utf8").split("\n");let at=2;while(at<diff.length){if(!diff[at]!.startsWith("@@ ")){at++;continue;}at++;const before:string[]=[],after:string[]=[];while(at<diff.length&&!diff[at]!.startsWith("@@ ")){const line=diff[at++]!;if(line.startsWith(" ")){before.push(line.slice(1));after.push(line.slice(1));}else if(line.startsWith("-"))before.push(line.slice(1));else if(line.startsWith("+"))after.push(line.slice(1));else if(!line)break;}const old=before.join("\n");expect(source.split(old).length).toBe(2);source=source.replace(old,after.join("\n"));}return source;}
test("retained stage waits for a separate admission and releases on all outcomes",async()=>{
 expect(new Ajv({strict:true}).compile(schema)(rows)).toBe(true);
 const tree=ts.createSourceFile("demand.ts",patched(),ts.ScriptTarget.Latest,true),node=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="retainedBrowserStageMemoryV1")!,code=ts.transpileModule(node.getText(tree).replace(/^export /u,"")+";return retainedBrowserStageMemoryV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,db=new Database(":memory:");
 try{for(const row of rows){let ran=false,held=false,released=false,checks=0;const abort=new AbortController();if(row.mode==="cancel")abort.abort();const ports={stageMemoryBytesV1:()=>2*1048576,withRootCommandCapacityV1:async(_label:any,body:any,options:any)=>{expect(options.environment.SEMIO_HOST_CAPACITY_GRANT).toBeUndefined();expect(options.environment.SEMIO_HOST_CAPACITY_PLAN).toBeUndefined();expect(options.retainReservation).toBe(true);expect(options.megabytes).toBe(2);if(row.mode==="refuse")throw Error("refused");held=true;try{return await body();}finally{held=false;released=true;}}},create=new Function(...Object.keys(ports),code)(...Object.values(ports)),memory=create({SEMIO_HOST_CAPACITY_GRANT:"parent",SEMIO_HOST_CAPACITY_PLAN:"parent"},()=>{if(row.mode==="lost"&&++checks===1)throw Error("lost");});let ok=true;
 try{await memory.hold({component:"bim",stage:"transpile",inputBytes:4},abort.signal,async()=>{expect(held).toBe(true);ran=true;if(row.mode==="fail")throw Error("failure");});}catch{ok=false;}
 expect(ran,row.name).toBe(row.ran);expect(ok,row.name).toBe(row.ok);expect(ok).toBe(Boolean((db.query("select ?1 = 'ok' as allowed").get(row.mode) as any).allowed));expect(memory.stats().waiting).toBe(0);expect(memory.stats().running).toBe(0);if(ran)expect(released).toBe(true);
 }}finally{db.close();}
});

