import Ajv from "ajv";
import { Database } from "bun:sqlite";
import { readFile } from "node:fs/promises";
const schema=JSON.parse(await readFile(new URL("./same-cut-native.schema.json",import.meta.url),"utf8"));
const data=JSON.parse(await readFile(new URL("./same-cut-native.cases.json",import.meta.url),"utf8"));
const validate=new Ajv({strict:false}).compile(schema);
if(!validate(data))throw Error("Invalid neutral fixture: "+JSON.stringify(validate.errors));
const db=new Database(":memory:");
db.exec("CREATE TABLE expected (category TEXT, name TEXT, seq INTEGER); CREATE TABLE seen (category TEXT, name TEXT, seq INTEGER)");
const addExpected=db.query("INSERT INTO expected VALUES (?,?,?)"),addSeen=db.query("INSERT INTO seen VALUES (?,?,?)");
data.requiredCommands.forEach((name:string,i:number)=>addExpected.run("command",name,i));
data.requiredHarnesses.forEach((name:string)=>addExpected.run("harness",name,0));
const relational=db.query(`SELECT NOT EXISTS (
 SELECT category,name,seq FROM expected EXCEPT SELECT category,name,seq FROM seen
) AND NOT EXISTS (
 SELECT category,name,seq FROM seen EXCEPT SELECT category,name,seq FROM expected
) AND NOT EXISTS (
 SELECT category,name FROM seen GROUP BY category,name HAVING COUNT(*) != 1
) AS exact`);
let failures=0;
for(const row of data.cases){
 db.exec("DELETE FROM seen");
 row.native.commands.forEach((name:string,i:number)=>addSeen.run("command",name,i));
 row.native.harnesses.forEach((name:string)=>addSeen.run("harness",name,0));
 const exact=Boolean((relational.get() as {exact:number}).exact);
 const accepted=row.native.kind==="managed-cut" && row.native.held && row.native.provenance && row.native.status==="ok" &&
  row.candidate.cut===row.native.cut && row.candidate.forms===row.native.forms && row.candidate.dependency===row.native.dependency && exact;
 const pass=accepted===row.accept;
 console.log(JSON.stringify({name:row.name,expected:row.accept,accepted,pass}));
 if(!pass)failures++;
}
db.close();
if(failures)process.exitCode=1;
