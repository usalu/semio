import{expect,test}from"bun:test";
import{readFileSync}from"node:fs";
import ts from"typescript";
import{DevScript}from"../🟦️.ts";
import{createMcpNativePreparationV1}from"../mcp-native-preparation.ts";

test("the finite MCP build route dispatches only to its publisher",async()=>{
 const calls:string[]=[],command=Object.create(DevScript.prototype) as any;
 command.runMcpBuild=async()=>{calls.push("build");};
 command.runMcpModel=async(id:string)=>{calls.push("model:"+id);};
 command.runMcpOs=async()=>{calls.push("stdio");};
 await command.runMcp(["build","os"]);
 expect(calls).toEqual(["build"]);
 await command.runMcp(["build","os","--model","note"]);
 expect(calls).toEqual(["build","model:note"]);
});

test("the shared native preparation loads without starting a gateway",async()=>{
 const preparation=await createMcpNativePreparationV1("/workspace",{} as never,{} as never,"prototype");
 expect(typeof preparation.stageNative).toBe("function");
 expect(typeof preparation.prepareCompiler).toBe("function");
 expect(typeof preparation.withPrerequisite).toBe("function");
});

test("the finite build method uses the shared producer without opening a service",()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),ast=ts.createSourceFile("dev.ts",source,ts.ScriptTarget.Latest,true),owner=ast.statements.find(ts.isClassDeclaration);
 const method=owner?.members.find(node=>ts.isMethodDeclaration(node)&&node.name.getText(ast)==="runMcpBuild");
 expect(method).toBeDefined();const body=method!.getText(ast);
 expect(body).toContain("createMcpNativePreparationV1");expect(body).toContain("stageNative(");
 expect(body).not.toContain("takeWarmMcpPreludeV1");expect(body).not.toContain("takeMcpPluginCatalog");expect(body).not.toContain("servePublishedMcpStdioV1");
});
