import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import rows from "./await.json" with {type:"json"};

test("the signing command awaits the signer before inspecting its result",()=>{
 const source=ts.createSourceFile("script.ts",readFileSync(new URL("../../🔐️consent/🔏️identity/📜️script.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),calls:import("typescript").CallExpression[]=[];
 const walk=(node:import("typescript").Node)=>{if(ts.isCallExpression(node)&&node.expression.getText(source)==="signStableIdentityV1")calls.push(node);ts.forEachChild(node,walk)};walk(source);
 expect(calls).toHaveLength(1);const actual=ts.isAwaitExpression(calls[0]!.parent),db=new Database(":memory:");
 try{for(const row of rows){const oracle=db.query("SELECT ?1='sign' AS awaits").get(row.verb) as {awaits:number};expect(Boolean(oracle.awaits)).toBe(row.awaits);if(row.verb==="sign")expect(actual).toBe(row.awaits);}}finally{db.close();}
});
