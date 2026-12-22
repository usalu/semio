import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import ts from "typescript";

test("React stage preparation precedes paid activation and serve",async()=>{
 const source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("playground.ts",source,ts.ScriptTarget.Latest,true);
 let attempt:ts.VariableDeclaration|undefined,renderer=-1;
 const visit=(node:ts.Node):void=>{if(ts.isVariableDeclaration(node)&&node.name.getText(tree)==="attempt")attempt=node;if(ts.isCallExpression(node)&&node.expression.getText(tree)==="runPlaygroundStageV1"&&node.arguments[1]?.getText(tree)==='"renderer-engine"')renderer=node.pos;ts.forEachChild(node,visit);};visit(tree);
 expect(attempt).toBeDefined();expect(renderer).toBeGreaterThan(0);expect(renderer).toBeLessThan(attempt!.pos);
 const code=ts.transpileModule(`return (${attempt!.initializer!.getText(tree)});`,{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,events:string[]=[];
 const run=new Function("invocation","withScriptInvocationCapacityReadyV1","withContainedScriptInvocationV1",code)({},async(_invocation:unknown,body:()=>Promise<void>)=>{events.push("admitted");return body();},async()=>{events.push("activation-or-serve");return {status:"completed"};});
 await run();expect(events).toEqual(["admitted","activation-or-serve"]);
});

test("ordinary browser preparation defers capacity through the same decision as the root",()=>{
 const source=readFileSync(new URL("../../../🟦️.ts",import.meta.url),"utf8");
 expect(source).toContain('playgroundDefersRootCapacityV1(request)');
 expect(source).toContain("withScriptInvocationCapacityReadyV1(this.invocation,()=>serveRootPlaygroundV1");
});

test("WGPU stages finish before the root books capacity for renderer preparation",()=>{
 const source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8");
 const child=source.indexOf('runPlaygroundStageV1(workspace, "browser-support"');
 const ready=source.indexOf("withScriptInvocationCapacityReadyV1(invocation",child);
 const renderer=source.indexOf("await ensureWgpuRenderer(workspace, invocation",child);
 expect(child).toBeGreaterThan(0);
 expect(ready).toBeGreaterThan(child);
 expect(renderer).toBeGreaterThan(ready);
});

test("the React root starts its reservation only when the playground requests it",()=>{
 const source=readFileSync(new URL("../".repeat(10)+"📜️script.ts",import.meta.url),"utf8");
 const tree=ts.createSourceFile("script.ts",source,ts.ScriptTarget.Latest,true);
 const visit=(node:ts.Node):boolean=>{
  if(ts.isCallExpression(node)&&node.expression.getText(tree)==="withLazyRootCommandCapacityV1")return true;
  return ts.forEachChild(node,child=>visit(child)||undefined)??false;
 };
 expect(visit(tree)).toBe(true);
});


test("ordinary React admits exact tooling before boot without changing existing-only service",()=>{
 const source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8");
 const existing=source.indexOf("if (request.serveExisting || request.rendererSourceCutDigest !== undefined) {");
 const prepare=source.indexOf('if (request.renderer === "react" && !request.sourceCut) await preparePlaygroundBrowserWasmV1(');
 const boot=source.indexOf('runPlaygroundStageV1(workspace, "boot-components"');
 expect(existing).toBeGreaterThan(0);expect(prepare).toBeGreaterThan(existing);expect(boot).toBeGreaterThan(prepare);
 const existingBranch=source.slice(existing,source.indexOf('if (request.renderer === "native")',existing));
 expect(existingBranch).toContain("return;");expect(existingBranch).not.toContain("preparePlaygroundBrowserWasmV1");
 const tree=ts.createSourceFile("playground.ts",source,ts.ScriptTarget.Latest,true);
 const fn=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="preparePlaygroundBrowserWasmV1");
 expect(fn).toBeDefined();const body=fn!.getText(tree);
 expect(body).toContain("frameworkOsEngineBindingsV1");expect(body).toContain("frameworkOsEngineDeliveriesV1");
 expect(body).toContain("NativeDependenciesScript");expect(body).toContain('runWithControl(["browser-wasm"], control)');expect(body).toContain("browserWasmToolingRequiredV1");
});
