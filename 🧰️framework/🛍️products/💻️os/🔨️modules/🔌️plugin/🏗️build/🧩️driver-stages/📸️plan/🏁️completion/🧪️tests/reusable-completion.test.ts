import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import ts from "typescript";
import rows from "./reusable-completion.json" with {type:"json"};

test("reusable completion only treats absent products and pin mismatch as misses",async()=>{
 const source=readFileSync(new URL("../👓️reading/🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("reader.ts",source,ts.ScriptTarget.Latest,true),nodes=tree.statements.filter(node=>ts.isClassDeclaration(node)&&node.name?.text==="ReusableCompletionMismatchV1"||ts.isFunctionDeclaration(node)&&node.name?.text==="withReusablePreparedBrowserCompletionV1"),code=ts.transpileModule(nodes.map(node=>node.getText(tree).replace(/^export /u,"")).join("\n")+";return {withReusablePreparedBrowserCompletionV1,ReusableCompletionMismatchV1};",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,db=new Database(":memory:");
 try{for(const row of rows){let api:any;const missing=()=>Object.assign(new Error("missing"),{code:"ENOENT"}),reader=async(...args:any[])=>{if(row.kind==="missing")throw missing();if(row.kind==="mismatch")throw new api.ReusableCompletionMismatchV1();if(row.kind==="invalid")throw Error("invalid");await args[5]({},async()=>{});};api=new Function("withBrowserCompletionsV1",code)(reader);let result="error";try{result=await api.withReusablePreparedBrowserCompletionV1("/",{},{},{},{}, {},async()=>{if(row.kind==="callback-missing")throw missing();})?"reused":"miss";}catch{}const oracle=db.query("select case when ?='success' then 'reused' when ? in ('missing','mismatch') then 'miss' else 'error' end result").get(row.kind,row.kind) as {result:string};expect(result).toBe(row.result);expect(result).toBe(oracle.result);}}finally{db.close();}
});
