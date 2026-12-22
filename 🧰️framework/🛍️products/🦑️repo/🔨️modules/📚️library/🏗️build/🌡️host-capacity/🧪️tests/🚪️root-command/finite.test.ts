import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import {rootPlaygroundDefersCapacityV1} from "../../../../🎛️commands/🌱️birth/🟦️.ts";
import cases from "./finite.json" with {type:"json"};
import {rootDevMcpBuildRequestV1,rootDevMcpModelBuildRequestV1} from "../../../../📦️packages/🟦️typescript/🎛️commands/🌱️birth/🟦️.ts";

test("finite MCP build uses lazy root capacity only for the exact route",()=>{
 const source=ts.createSourceFile("root.ts",readFileSync("📜️script.ts","utf8"),ts.ScriptTarget.Latest,true);
 let selected:ts.IfStatement|undefined;
 const visit=(node:ts.Node):void=>{if(ts.isIfStatement(node)&&node.expression.getText(source).includes("rootDevMcpBuildRequestV1")&&node.thenStatement.getText(source).includes("withLazyRootCommandCapacityV1"))selected=node;ts.forEachChild(node,visit);};visit(source);
 expect(selected).toBeDefined();
 const evaluate=Function("args","rootDevMcpBuildRequestV1","rootDevMcpModelBuildRequestV1","rootPlaygroundDefersCapacityV1","return "+selected!.expression.getText(source));
 const db=new Database(":memory:");
 try{for(const row of cases){const oracle=db.query("select (json_array_length(?1)=4 and json_extract(?1, '$[0]')='dev' and json_extract(?1, '$[1]')='mcp' and json_extract(?1, '$[2]')='build' and json_extract(?1, '$[3]')='os') or (json_extract(?1, '$[0]')='dev' and json_extract(?1, '$[1]')='playground' and json_extract(?1, '$[3]')='react') as lazy").get(JSON.stringify(row.argv)) as {lazy:number};expect(Boolean(oracle.lazy)).toBe(row.lazy);expect(evaluate(row.argv,rootDevMcpBuildRequestV1,rootDevMcpModelBuildRequestV1,rootPlaygroundDefersCapacityV1)).toBe(row.lazy);}expect(evaluate(["dev","mcp","build","os","--model","note"],rootDevMcpBuildRequestV1,rootDevMcpModelBuildRequestV1,rootPlaygroundDefersCapacityV1)).toBe(true);expect(evaluate(["dev","mcp","build","os","--model","../note"],rootDevMcpBuildRequestV1,rootDevMcpModelBuildRequestV1,rootPlaygroundDefersCapacityV1)).toBe(false);expect(evaluate(["dev","mcp","build","os","--model","note","--source-digest","a".repeat(64)],rootDevMcpBuildRequestV1,rootDevMcpModelBuildRequestV1,rootPlaygroundDefersCapacityV1)).toBe(true);expect(evaluate(["dev","mcp","build","os","--model","note","--source-digest","../cut"],rootDevMcpBuildRequestV1,rootDevMcpModelBuildRequestV1,rootPlaygroundDefersCapacityV1)).toBe(false);}finally{db.close();}
});
