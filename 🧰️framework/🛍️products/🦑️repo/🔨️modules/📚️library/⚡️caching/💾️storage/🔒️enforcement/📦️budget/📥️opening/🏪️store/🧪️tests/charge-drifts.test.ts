import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import ts from "typescript";

test("partition charge drift agrees with an independent SQLite comparison",()=>{
 const source=ts.createSourceFile("reservation.ts",readFileSync(new URL("../🎟️reservation/🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),node=source.statements.find(value=>ts.isFunctionDeclaration(value)&&value.name?.text==="repositoryCacheChargeDriftsV1");
 expect(node).toBeDefined();if(!node)throw Error("Charge drift owner required");
 const code=ts.transpileModule(node.getText(source).replace(/^export /u,"")+";return repositoryCacheChargeDriftsV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,partitions={graph:{directory:"/g",maximumArtifactBytes:100},tools:{directory:"/t",maximumArtifactBytes:200},state:{directory:"/s",maximumArtifactBytes:300}},receipts=new Map([["/g/m/graph.json",{owner:"repository:graph-store",bytes:90}],["/t/m/tooling.json",{owner:"repository:tooling-store",bytes:200}],["/s/m/state.json",{owner:"foreign",bytes:1}]]),run=new Function("repositoryCacheBudgetV1","readChargeV1","join",code)(()=>({partitions}),(path:string,owner:string)=>{const row=receipts.get(path);return row?.owner===owner?row:undefined;},join),db=new Database(":memory:");
 try{db.exec("create table charges(partition text, receipt integer, policy integer, owner text, expected text)");db.query("insert into charges values(?,?,?,?,?)").run("graph",90,100,"repository:graph-store","repository:graph-store");db.query("insert into charges values(?,?,?,?,?)").run("tools",200,200,"repository:tooling-store","repository:tooling-store");db.query("insert into charges values(?,?,?,?,?)").run("state",1,300,"foreign","repository:state-store");expect(run("/workspace")).toEqual(db.query("select partition,receipt,policy from charges where owner=expected and receipt<>policy").all());}finally{db.close();}
});
