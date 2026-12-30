import {test,expect} from "bun:test";
import {readFile} from "node:fs/promises";
import {Database} from "bun:sqlite";
import ts from "typescript";
test("Wasm publication forwards the issued callback to its actual destination owner",async()=>{
 const p="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🕸️wasm/🔣️policy/🟦️.ts",source=await readFile(p,"utf8"),tree=ts.createSourceFile(p,source,ts.ScriptTarget.Latest,true);
 const calls:import("typescript").CallExpression[]=[];function visit(n:import("typescript").Node){if(ts.isCallExpression(n)&&n.expression.getText(tree)==="stageRepositoryArtifacts")calls.push(n);ts.forEachChild(n,visit)}visit(tree);
 const db=new Database(":memory:");try{const oracle=db.query("select 4 n").get() as {n:number};expect(calls).toHaveLength(1);expect(calls[0]!.arguments.length).toBe(oracle.n);expect(calls[0]!.arguments[3]!.getText(tree)).toContain("onPublished:options.onPublished")}finally{db.close()}
});
