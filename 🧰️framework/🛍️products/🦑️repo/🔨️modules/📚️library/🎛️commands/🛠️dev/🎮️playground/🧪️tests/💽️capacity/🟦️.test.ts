import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import ts from "typescript";

test("React stage preparation precedes paid activation and serve",async()=>{
 const source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("playground.ts",source,ts.ScriptTarget.Latest,true);
 let attempt:ts.VariableDeclaration|undefined,renderer=-1;
 const visit=(node:ts.Node):void=>{if(ts.isVariableDeclaration(node)&&node.name.getText(tree)==="attempt")attempt=node;if(ts.isCallExpression(node)&&node.expression.getText(tree)==="runPlaygroundStageV1"&&node.arguments[1]?.getText(tree)==='"renderer-engines"')renderer=node.pos;ts.forEachChild(node,visit);};visit(tree);
 expect(attempt).toBeDefined();expect(renderer).toBeGreaterThan(0);expect(renderer).toBeLessThan(attempt!.pos);
 const code=ts.transpileModule(`return (${attempt!.initializer!.getText(tree)});`,{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,events:string[]=[];
 const run=new Function("invocation","withScriptInvocationCapacityReadyV1","withContainedScriptInvocationV1",code)({},async(_invocation:unknown,body:()=>Promise<void>)=>{events.push("admitted");return body();},async()=>{events.push("activation-or-serve");return {status:"completed"};});
 await run();expect(events).toEqual(["admitted","activation-or-serve"]);
});

test("existing servers and non-React requests still wait before serving",()=>{
 const source=readFileSync(new URL("../../../🟦️.ts",import.meta.url),"utf8");
 expect(source).toContain('request.renderer === "react" && !request.serveExisting');
 expect(source).toContain("withScriptInvocationCapacityReadyV1(this.invocation,()=>serveRootPlaygroundV1");
});
