import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "../🧪️names.json" with {type:"json"};
import {resolveWorkerNameV1,workerNamesTextV1} from "../🟦️.ts";

test("worker names resolve exact identities and unique whole-segment suffixes",()=>{
 const db=new Database(":memory:");
 try{for(const row of cases){db.exec("DROP TABLE IF EXISTS workers; CREATE TABLE workers(name TEXT)");for(const name of row.known)db.query("INSERT INTO workers VALUES (?)").run(name);const result=db.query(`WITH matches AS (SELECT name, CASE WHEN lower(name)=lower($name) THEN 0 ELSE 1 END rank FROM workers WHERE lower(name)=lower($name) OR lower(name) LIKE '%-' || lower($name)) SELECT CASE WHEN count(*)=1 THEN min(name) END AS value FROM matches WHERE rank=(SELECT min(rank) FROM matches)`).get({$name:row.requested}) as {value:string|null};expect(resolveWorkerNameV1(row.requested,row.known),row.id).toBe(row.resolved);expect(result.value,row.id).toBe(row.resolved);}}finally{db.close();}
});
test("worker listing is unique, sorted and localized",()=>{expect(workerNamesTextV1(["g1-m12","g1-m03","g1-m12"],"en")).toBe("Known workers: g1-m03, g1-m12");expect(workerNamesTextV1(["g1-m12","g1-m03"],"de")).toBe("Bekannte Rechner: g1-m03, g1-m12");});
