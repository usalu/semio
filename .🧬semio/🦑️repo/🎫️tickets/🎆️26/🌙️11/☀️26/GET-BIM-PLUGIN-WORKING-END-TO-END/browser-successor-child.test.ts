import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import ts from "typescript";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
test("owned cut frame admits only its exact successor PID and source",async()=>{
 const ticket=new URL(".",import.meta.url),diff=readFileSync(new URL("./browser-successor-child.patch",ticket),"utf8").split("\n"),schema=JSON.parse(diff.find(line=>line.startsWith('+{"$schema"'))!.slice(1)),valid=new Ajv({strict:true}).compile(schema.definitions.Successor),pid=123,cut={version:1,sourceRoot:"/cut",sourceDigest:"a".repeat(64)},frame={identity:{pid,sourceDigest:cut.sourceDigest,owner:"agent:next",port:6308},offer:{endpoint:"http://127.0.0.1:1234/ready",secret:"b".repeat(64)}};
 expect(valid(frame)).toBe(true);
 const path="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🟦️.ts";let source=readFileSync(path,"utf8"),at=diff.indexOf("--- a/"+path)+2;expect(at).toBeGreaterThan(1);while(at<diff.length){if(!diff[at]!.startsWith("@@ ")){at++;continue;}at++;const before:string[]=[],after:string[]=[];while(at<diff.length&&!diff[at]!.startsWith("@@ ")){const line=diff[at++]!;if(line.startsWith(" ")){before.push(line.slice(1));after.push(line.slice(1));}else if(line.startsWith("-"))before.push(line.slice(1));else if(line.startsWith("+"))after.push(line.slice(1));else if(!line)break;}const old=before.join("\n");expect(source.split(old).length).toBe(2);source=source.replace(old,after.join("\n"));}
 const tree=ts.createSourceFile("cut.ts",source,ts.ScriptTarget.Latest,true),node=tree.statements.find(n=>ts.isFunctionDeclaration(n)&&n.name?.text==="admitReceivedPlaygroundSuccessorV1")!,code=ts.transpileModule(node.getText(tree).replace(/^export /u,"")+";return admitReceivedPlaygroundSuccessorV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,{validateJsonSchemaSubset}=await import(resolve("🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts")),run=new Function("validateJsonSchemaSubset","wireSchema",code)(validateJsonSchemaSubset,schema),db=new Database(":memory:");
 try{for(const [mutation,value] of [["none",frame],["pid",{...frame,identity:{...frame.identity,pid:124}}],["cut",{...frame,identity:{...frame.identity,sourceDigest:"c".repeat(64)}}],["extra",{...frame,extra:true}],["endpoint",{...frame,offer:{...frame.offer,endpoint:"http://example.com/ready"}}]] as const){let ok=true;try{const selected=run(value,cut,pid);expect(Object.isFrozen(selected.identity)).toBe(true);}catch{ok=false;}expect(ok,mutation).toBe(Boolean((db.query("select ?1 = 'none' as ok").get(mutation) as any).ok));}
 }finally{db.close();}
});

