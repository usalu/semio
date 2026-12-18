import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import Ajv from "ajv";
import ts from "typescript";
import {Database} from "bun:sqlite";
import schema from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌱️birth/🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./funding-fields.json" with {type:"json"};

test("the darwin lane birth declares exactly the fields of the funded factory contract, agreeing with Ajv and SQLite",()=>{
 const text=readFileSync(new URL("../🔗️attach/🟦️.ts",import.meta.url),"utf8"),file=ts.createSourceFile("attach.ts",text,ts.ScriptTarget.Latest,true),keys:string[]=[];
 const visit=(node:ts.Node)=>{if(ts.isCallExpression(node)&&ts.isIdentifier(node.expression)&&node.expression.text==="withRepositoryCacheStoreFundedChildStorageV1"){const funding=node.arguments[2];if(funding&&ts.isObjectLiteralExpression(funding))for(const property of funding.properties)if(ts.isPropertyAssignment(property)||ts.isShorthandPropertyAssignment(property))keys.push(property.name.getText(file));}ts.forEachChild(node,visit);};
 visit(file);
 const required=schema.definitions.Funding.required,db=new Database(":memory:");
 try{
  expect(required).toEqual(fixture.required);
  db.exec("create table declared(k text);create table needed(k text)");for(const key of keys)db.query("insert into declared values(?)").run(key);for(const key of required)db.query("insert into needed values(?)").run(key);
  const missing=db.query("select k from needed where k not in (select k from declared)").all(),foreign=db.query("select k from declared where k not in (select k from needed)").all();
  expect(missing).toEqual([]);expect(foreign).toEqual([]);
  expect(new Ajv({strict:false}).compile({type:"object",required:[...required],additionalProperties:false,properties:Object.fromEntries(required.map(key=>[key,{}]))})(Object.fromEntries(keys.map(key=>[key,true])))).toBe(true);
 }finally{db.close();}
});
