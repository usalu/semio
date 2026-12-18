import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import ts from "typescript";
import {Database} from "bun:sqlite";
import fixture from "./commit.json" with {type:"json"};

test("the lane birth commits its funded child allocation before it returns, agreeing with SQLite",()=>{
 const text=readFileSync(new URL(fixture.file,import.meta.url),"utf8"),file=ts.createSourceFile("setup.ts",text,ts.ScriptTarget.Latest,true),calls:string[]=[];
 const visit=(node:ts.Node)=>{if(ts.isCallExpression(node)&&ts.isIdentifier(node.expression)&&node.expression.text===fixture.callbackOwner){const body=node.arguments[1];if(body)(function walk(inner:ts.Node){if(ts.isCallExpression(inner)&&ts.isPropertyAccessExpression(inner.expression))calls.push(inner.expression.getText(file));ts.forEachChild(inner,walk);})(body);}ts.forEachChild(node,visit);};
 visit(file);
 const db=new Database(":memory:");
 try{db.exec("create table seen(c text);create table needed(c text)");for(const call of calls)db.query("insert into seen values(?)").run(call);for(const call of fixture.required)db.query("insert into needed values(?)").run(call);
  expect(db.query("select c from needed where c not in (select c from seen)").all()).toEqual([]);
  for(const call of fixture.required)expect(calls).toContain(call);
 }finally{db.close();}
});
