import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {join,resolve} from "node:path";
import ts from "typescript";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import rows from "./browser-successor-entry-vectors.json" with {type:"json"};
import schema from "./browser-successor-entry-vectors.schema.json" with {type:"json"};
test("captured successor entry requires genuine loader, exact Original and held child",async()=>{
 expect(new Ajv({strict:true}).compile(schema)(rows)).toBe(true);
 const file=readFileSync(new URL("./browser-successor-captured-entry.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("entry.ts",file,ts.ScriptTarget.Latest,true),node=tree.statements.find(n=>ts.isFunctionDeclaration(n)&&n.name?.text==="runCapturedBuildSourceV1")!,text=node.getText(tree).replace(/^export /u,"").replace("import.meta.semioCapturedImplementationIdentity","implementationIdentity").replace("import.meta.semioCapturedLoaderIdentity","loaderIdentity"),code=ts.transpileModule(text+";return runCapturedBuildSourceV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,db=new Database(":memory:");
 try{for(const row of rows){const events:string[]=[],invocation={capabilities:{}},cut={},control={},proof={root:"/host",recheck:()=>events.push("recheck")},fakeProcess={argv:["bun","loader","digest"],execPath:"bun",cwd:()=>"/overlay",env:{}},ports={join,resolve,process:fakeProcess,implementationIdentity:"image",loaderIdentity:"loader",requireCapturedBuildCommandV1:()=>{if(row.mode==="proof")throw Error("proof");events.push("proof");},adoptCapturedBuildCommandV1:()=>events.push("adopt"),rootDevPlaygroundRequestV1:()=>row.mode==="request"?null:{sourceCutDigest:"a".repeat(64),renderer:"react",profile:"prototype",variant:"bim"},realpath:async()=>"/overlay",receiveScriptProcessInvocation:async(_e:any,body:any)=>body(invocation),readNativeCallerAuthorityV1:()=>({repositoryRoot:"/repo"}),readOwnedBuildInvocationV1:()=>({codeRoot:row.mode==="root"?"/other":"/host"}),issueRepositoryScriptProvidersV1:()=>events.push("providers"),withRootReceivedPlaygroundV1:async(_r:any,_a:any,_i:any,body:any)=>body(),rootReceivedPlaygroundV1:()=>row.mode==="scope"?undefined:{workspace:"/repo",root:"/overlay",cut,control},receivedPlaygroundSuccessorV1:()=>({}),admitRootReceivedPlaygroundDependenciesV1:()=>row.mode!=="dependency",ServeScript:class{async runWithReceivedPlaygroundV1(){expect(fakeProcess.argv[1]).toBe("/overlay/📜️script.ts");events.push("serve");}}},run=new Function(...Object.keys(ports),code)(...Object.values(ports));let ok=true;
 try{await run(["dev","playground","bim","react","prototype","--source-cut="+"a".repeat(64)],proof);}catch(error){ok=false;if(row.mode==="ok")throw error;}
 expect(ok,row.mode).toBe(row.ok);expect(ok).toBe(Boolean((db.query("select ?1 = 'ok' as ok").get(row.mode) as any).ok));expect(fakeProcess.argv).toEqual(["bun","loader","digest"]);expect(events.includes("serve")).toBe(row.ok);
 }}finally{db.close();}
});

