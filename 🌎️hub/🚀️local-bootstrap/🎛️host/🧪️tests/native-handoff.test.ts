import {test,expect} from "bun:test";
import ts from "typescript";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import fixture from "./native-handoff.json";
test("issued runtime entry initializes Native and Cargo uses registered Bun",()=>{
 const db=new Database(":memory:");try{db.exec("create table calls(name text,position integer)");for(const row of fixture.cases){db.exec("delete from calls");const text=readFileSync(row.path,"utf8"),source=ts.createSourceFile(row.path,text,ts.ScriptTarget.Latest,true),fn=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text===row.owner);if(!fn)throw Error("owner absent: "+row.owner);function visit(node:ts.Node){if(ts.isCallExpression(node))db.query("insert into calls values(?,?)").run(node.expression.getText(source),node.getStart(source));ts.forEachChild(node,visit)}visit(fn);const positions=[row.before,row.after].map(name=>db.query<{position:number},[string]>("select min(position) as position from calls where name=?").get(name)?.position);expect(positions.every(x=>typeof x==="number"),row.id).toBe(true);expect(positions[0]!,row.id).toBeLessThan(positions[1]!);}}finally{db.close()}
});
