import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import fixture from "./bindings.json";

test("graph entry exposes the identical initialized script-input functions and worker reuses them",async()=>{
 const graph=await import("../../../../../../🕸️graph/🟦️.ts"),source=await import("../../../../../../🕸️graph/📥️inference/🧭️script-inputs/🟨️.mjs");
 const db=new Database(":memory:");try{
  const rows=db.query("select value from json_each(?1)").all(JSON.stringify(fixture.bindings)) as {value:string}[];
  for(const {value} of rows){expect(typeof (source as any)[value]).toBe("function");expect((graph as any)[value]).toBe((source as any)[value]);}
 }finally{db.close();}
 const worker=readFileSync(new URL("../../👷️worker.ts",import.meta.url),"utf8"),file=ts.createSourceFile("worker.ts",worker,ts.ScriptTarget.Latest,true,ts.ScriptKind.TS);let graphImports=0,scriptImports=0;
 function visit(node:ts.Node){if(ts.isCallExpression(node)&&node.expression.kind===ts.SyntaxKind.ImportKeyword&&ts.isStringLiteral(node.arguments[0])){const path=node.arguments[0].text;if(path==="../../../../🕸️graph/🟦️.ts")graphImports++;if(path.endsWith("🧭️script-inputs/🟨️.mjs"))scriptImports++;}ts.forEachChild(node,visit);}visit(file);
 expect(graphImports).toBe(1);expect(scriptImports).toBe(0);
});
