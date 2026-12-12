import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import ts from "typescript";
import {Database} from "bun:sqlite";
test("admitted current host closure, retained cut and model contract must match exactly",async()=>{
 const file=readFileSync(new URL("./browser-successor-compatibility.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("compat.ts",file,ts.ScriptTarget.Latest,true),node=tree.statements.find(n=>ts.isFunctionDeclaration(n)&&n.name?.text==="requireRetainedBrowserHostCompatibilityV1")!,code=ts.transpileModule(node.getText(tree).replace(/^export /u,"")+";return requireRetainedBrowserHostCompatibilityV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,{cargoProvenanceRowsDigestV1}=await import(resolve("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts")),db=new Database(":memory:");
 try{for(const mode of ["ok","unadmitted","root","entry","omitted","host","cut","model","expired"]){const source={},model={},invocation={},control={signal:new AbortController().signal},rows=[["contract/a","a".repeat(64)],["contract/b","b".repeat(64)]] as const,expected=cargoProvenanceRowsDigestV1(rows),contract={schema:"contract",digest:expected},snapshot={root:mode==="root"?"/other":"/host",entry:mode==="entry"?"else.ts":"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🤝️successor/📥️captured/🟦️.ts",files:rows.slice(0,mode==="omitted"?1:2).map(([path,sha256])=>({path,sha256}))};let checks=0;
 const ports={resolve,cargoProvenanceRowsDigestV1,requireAdmittedBuildSourceClosureV1:()=>{if(mode==="unadmitted")throw Error("unadmitted");},readOwnedBuildInvocationV1:()=>({codeRoot:"/host"}),requireRetainedBrowserSourceV1:()=>{if(mode==="expired"&&++checks>1)throw Error("expired");return {sourceRoot:"/cut"};},requireRetainedBrowserModelV1:()=>({source,model:{root:"/model",recheck:async()=>{}}}),isHostGuestContractPathV1:(path:string)=>path.startsWith("contract/"),hostGuestContractIdentityV1:async(root:string)=>({...contract,digest:root==="/host"&&mode==="host"||root==="/cut"&&mode==="cut"?"0".repeat(64):expected}),readHostGuestContractIdentityV1:async()=>({...contract,digest:mode==="model"?"0".repeat(64):expected})},run=new Function(...Object.keys(ports),code)(...Object.values(ports));let ok=true;
 try{await run("/repo",[],invocation,control,source,model,snapshot);}catch{ok=false;}
 expect(ok,mode).toBe(Boolean((db.query("select ?1 = 'ok' as ok").get(mode) as any).ok));
 }}finally{db.close();}
});

