import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import ts from "typescript";
import {Database} from "bun:sqlite";
test("successor serves only after exact lease and byte rechecks",async()=>{
 const path="🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🌐️serve/🟦️.ts",diff=readFileSync(new URL("./browser-successor-serve.patch",import.meta.url),"utf8").split("\n");let source=readFileSync(path,"utf8"),at=2;while(at<diff.length){if(!diff[at]!.startsWith("@@ ")){at++;continue;}at++;const before:string[]=[],after:string[]=[];while(at<diff.length&&!diff[at]!.startsWith("@@ ")){const line=diff[at++]!;if(line.startsWith(" ")){before.push(line.slice(1));after.push(line.slice(1));}else if(line.startsWith("-"))before.push(line.slice(1));else if(line.startsWith("+"))after.push(line.slice(1));else if(!line)break;}const old=before.join("\n");expect(source.split(old).length).toBe(2);source=source.replace(old,after.join("\n"));}
 const tree=ts.createSourceFile("serve.ts",source,ts.ScriptTarget.Latest,true),node=tree.statements.find(n=>ts.isFunctionDeclaration(n)&&n.name?.text==="publishSuccessorServeReadyV1")!,code=ts.transpileModule(node.getText(tree).replace(/^export /u,"")+";return publishSuccessorServeReadyV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,db=new Database(":memory:");
 try{for(const mode of ["ok","before","after","lease","ack"]){const events:string[]=[],lease={pid:process.pid,owner:"agent:next",port:6308,state:"starting"},successor={identity:{},offer:{}},signal=new AbortController().signal;let active:any,verifies=0;const ports={process,publishServeInstanceLeaseV1:(_l:any,value:any)=>{events.push("publish");active=value;},readServeInstanceLeaseV1:()=>mode==="lease"?{...active,port:6309}:active,acknowledgeBrowserSuccessorV1:async(_o:any,_i:any,_s:any,recheck:any)=>{events.push("ack-attempt");await recheck();if(mode==="ack")throw Error("ack");events.push("ack");}},run=new Function(...Object.keys(ports),code)(...Object.values(ports));let ok=true;
 try{await run({},lease,successor,signal,async()=>{events.push("verify");verifies++;if(mode==="before"||mode==="after"&&verifies===2)throw Error("verify");});}catch{ok=false;}
 expect(ok,mode).toBe(Boolean((db.query("select ?1 = 'ok' as ok").get(mode) as any).ok));expect(events.includes("ack"),mode).toBe(mode==="ok");if(mode==="ok")expect(events).toEqual(["verify","publish","ack-attempt","verify","ack"]);if(mode==="before")expect(events).toEqual(["verify"]);
 }}finally{db.close();}
});

