import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import cases from "./🔣️source-cut-binding.json" with {type:"json"};

test("mixed staging compares the held singleton source root and digest",()=>{
 const text=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("staging.ts",text,ts.ScriptTarget.Latest,true);
 let guard:ts.IfStatement|undefined;
 const visit=(node:ts.Node)=>{if(ts.isIfStatement(node)&&node.thenStatement.getText(tree).includes("Mixed package owners use different source roots"))guard=node;ts.forEachChild(node,visit);};
 visit(tree);
 expect(guard).toBeDefined();
 if(!guard)throw Error("Actual mixed source guard required");
 const expression=guard.expression.getText(tree),refuse=new Function("source","actualSource","return !!("+expression+");"),db=new Database(":memory:");
 try{for(const row of cases.cases){const source={root:"/cut",digest:"a".repeat(64)},actualSource={root:row.sameRoot?source.root:"/foreign",digest:row.sameDigest?source.digest:"b".repeat(64)},oracle=Boolean(db.query("select ? = ? and ? = ?").values(source.root,actualSource.root,source.digest,actualSource.digest)[0]![0]);expect(oracle,row.id).toBe(row.accepted);expect(!refuse(source,actualSource),row.id).toBe(row.accepted);}}finally{db.close();}
});
