import {test,expect} from "bun:test";
import ts from "typescript";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import fixture from "./native-startup.json";

test("the Hub owner initializes the actual Node native implementation after caller admission and before source work",()=>{
 const source=ts.createSourceFile("hub.ts",readFileSync(new URL("../../🏃️execution/🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),fn=source.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text==="withBuiltLocalHubHostV1");if(!fn)throw Error("Hub owner absent");
 const calls:{name:string;position:number}[]=[];function visit(node:ts.Node){if(ts.isCallExpression(node))calls.push({name:node.expression.getText(source),position:node.getStart(source)});ts.forEachChild(node,visit)}visit(fn);
 const db=new Database(":memory:");try{db.exec("create table calls(name text,position integer)");for(const row of calls)db.query("insert into calls values(?,?)").run(row.name,row.position);const positions=fixture.order.map(name=>db.query<{position:number},[string]>("select min(position) as position from calls where name=?").get(name)?.position);expect(positions.every(position=>typeof position==="number")).toBe(true);expect(positions).toEqual([...positions].sort((a,b)=>a!-b!));}finally{db.close()}
});
