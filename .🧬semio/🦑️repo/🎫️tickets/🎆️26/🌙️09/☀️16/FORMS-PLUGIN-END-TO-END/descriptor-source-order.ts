import { readFile } from "node:fs/promises";
import { Database } from "bun:sqlite";
import ts from "typescript";
const fixture=JSON.parse(await readFile(new URL("./descriptor-source-order.json",import.meta.url),"utf8"));
const db=new Database(":memory:");
db.exec("CREATE TABLE event (seq INTEGER, kind TEXT, cut TEXT, graph TEXT)");
const insert=db.query("INSERT INTO event VALUES (?, ?, ?, ?)");
const oracle=db.query(`SELECT
  COALESCE(MAX(CASE WHEN kind = 'native-emitter' THEN seq END), 0) AS emitter,
  COALESCE(MAX(CASE WHEN kind = 'component' THEN seq END), 0) AS component,
  COALESCE(MAX(CASE WHEN kind = 'source-admitted' THEN seq END), 0) AS admitted,
  COALESCE(MAX(CASE WHEN kind = 'source-refused' THEN seq END), 0) AS refused,
  COUNT(DISTINCT cut) AS cuts,
  COUNT(DISTINCT CASE WHEN graph IS NOT NULL THEN graph END) AS graphs,
  SUM(CASE WHEN kind = 'native-emitter' THEN 1 ELSE 0 END) AS nativeBuilds,
  SUM(CASE WHEN kind = 'component' THEN 1 ELSE 0 END) AS componentBuilds
 FROM event`);
function valid(events:any[], expected:any) {
 db.exec("DELETE FROM event");
 events.forEach((e,i)=>insert.run(i+1,e.kind,e.cut,e.graph??null));
 const r:any=oracle.get();
 return r.cuts===1 && r.graphs<=1 && r.nativeBuilds===expected.nativeBuilds && r.componentBuilds===expected.componentBuilds &&
  (!r.emitter || r.admitted>0 && r.admitted<r.emitter) &&
  (!r.component || r.admitted>0 && r.admitted<r.component) &&
  (!r.refused || !r.emitter && !r.component);
}
for (const row of fixture.cases) if(!valid(row.events,row)) throw Error("independent oracle rejected fixture: "+row.name);
const p="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts";
const source=await readFile(p,"utf8"),tree=ts.createSourceFile(p,source,ts.ScriptTarget.Latest,true);
const fn=tree.statements.find((n:any)=>ts.isFunctionDeclaration(n)&&n.name?.text==="runRepositoryComponentDriverRootedV1");
if(!fn)throw Error("actual rooted driver absent");
const calls:any[]=[];function visit(n:any){if(ts.isCallExpression(n))calls.push(n);ts.forEachChild(n,visit)}visit(fn);
const where=(name:string)=>calls.find((n:any)=>n.expression.getText(tree)===name)?.getStart(tree);
const emitter=where("ensureFreshDescriptorEmitterV1"),driver=where("runNativeBuildDriverV1");
if(emitter===undefined||driver===undefined)throw Error("actual owner call missing");
const actual=emitter<driver
 ? [{kind:"seal",cut:"A"},{kind:"native-emitter",cut:"A"},{kind:"source-refused",cut:"A",graph:"G"}]
 : [{kind:"seal",cut:"A"},{kind:"source-refused",cut:"A",graph:"G"}];
const pass=valid(actual,fixture.cases[0]);
console.log(JSON.stringify({emitterBeforeDriver:emitter<driver,fixture:"source-refusal",actual,pass}));
db.close();
if(!pass)process.exitCode=1;
