import {test,expect} from "bun:test";
import {readFile} from "node:fs/promises";
import {Database} from "bun:sqlite";
import ts from "typescript";
const file="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🌐️vite/📥️inputs/🟦️.ts";
test("Vite artifact custody selects the issued generation scope",async()=>{
 const source=await readFile(file,"utf8"),tree=ts.createSourceFile(file,source,ts.ScriptTarget.Latest,true),node=tree.statements.find(x=>ts.isFunctionDeclaration(x)&&x.name?.text==="withViteArtifactInputsV1");if(!node)throw Error("missing Vite owner");
 const code=ts.transpileModule(node.getText(tree).replace(/^export /u,""),{compilerOptions:{target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.None}}).outputText,db=new Database(":memory:");
 try{for(const scenario of [{scope:false,empty:false},{scope:true,empty:false},{scope:true,empty:true}]){
  const events:string[]=[],invocation={},store={invocation,storage:{},control:{}},actual={},group={};
  const deps:Record<string,unknown>={readViteArtifactInputsV1:(v:unknown)=>v,withArtifactStorageOperationV1:async(_o:unknown,body:Function)=>{events.push("storage");return body(actual)},withRepositoryArtifactGroupV1:async(o:{retainFileDigests?:boolean},body:Function)=>{events.push(o.retainFileDigests?"group:digest":"group");return body(group)},withRepositoryArtifactGroupTaskV1:async(g:unknown,_i:unknown,body:Function)=>{if(g!==group)throw Error("group");events.push("task");return body({control:actual})}};
  const run=new Function(...Object.keys(deps),code+";return withViteArtifactInputsV1")(...Object.values(deps)),options={workspace:"/workspace",invocation,store,control:{},requests:scenario.empty?[]:[{path:"/input"}],...(scenario.scope?{artifactInputScope:async(g:unknown,body:Function)=>{expect(g).toBe(group);events.push("scope");const result=await body();events.push("scope-recheck");return result}}:{})};
  let ok=true;try{expect(await run(options,async(c:unknown)=>{expect(c).toBe(actual);events.push("body");return "ok"})).toBe("ok")}catch{ok=false}
  const oracle=db.query("select case when ?1=1 and ?2=1 then 0 else 1 end ok").get(Number(scenario.scope),Number(scenario.empty)) as {ok:number};expect(Number(ok)).toBe(oracle.ok);
  if(scenario.scope&&!scenario.empty)expect(events).toEqual(["group:digest","scope","task","body","scope-recheck"]);
  if(!scenario.scope)expect(events).toEqual(["group","task","body"]);
 }}finally{db.close()}
});

test("generation scope must accept one task and await it",async()=>{
 const source=await readFile(file,"utf8"),tree=ts.createSourceFile(file,source,ts.ScriptTarget.Latest,true),node=tree.statements.find(x=>ts.isFunctionDeclaration(x)&&x.name?.text==="withViteArtifactInputsV1")!;
 const code=ts.transpileModule(node.getText(tree).replace(/^export /u,""),{compilerOptions:{target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.None}}).outputText;
 for(const mode of ["none","twice","early"]){
  const inv={},group={},deps:Record<string,unknown>={readViteArtifactInputsV1:(v:unknown)=>v,withRepositoryArtifactGroupV1:async(_o:unknown,body:Function)=>body(group),withRepositoryArtifactGroupTaskV1:async(_g:unknown,_i:unknown,body:Function)=>body({control:{}})};
  const run=new Function(...Object.keys(deps),code+";return withViteArtifactInputsV1")(...Object.values(deps));
  const scope=async(_g:unknown,body:Function)=>{if(mode==="none")return;if(mode==="twice"){const work=body();body();return work}body();};
  await expect(run({workspace:"/w",invocation:inv,store:{invocation:inv},control:{},requests:[{}],artifactInputScope:scope},async()=>{if(mode==="early")await new Promise(r=>setTimeout(r,10));return 1})).rejects.toThrow();
 }
});

test("real Vite build forwards its scope without moving the capacity boundary",async()=>{
 const p="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🌐️vite/🟦️.ts",source=await readFile(p,"utf8"),tree=ts.createSourceFile(p,source,ts.ScriptTarget.Latest,true),node=tree.statements.find(x=>ts.isFunctionDeclaration(x)&&x.name?.text==="buildViteArtifact");if(!node)throw Error("missing build");
 const calls:import("typescript").CallExpression[]=[];function visit(n:import("typescript").Node){if(ts.isCallExpression(n)&&n.expression.getText(tree)==="withViteArtifactInputsV1")calls.push(n);ts.forEachChild(n,visit)}visit(node);
 expect(calls).toHaveLength(1);expect(calls[0]!.arguments[0]!.getText(tree)).toContain("artifactInputScope:options.artifactInputScope");
 const text=node.getText(tree);expect(text.indexOf("withViteCompilerCapacityV1")).toBeLessThan(text.indexOf("withAdditionalViteInputsV1"));expect(text.indexOf("withAdditionalViteInputsV1")).toBeLessThan(text.indexOf("withViteArtifactInputsV1"));
});
