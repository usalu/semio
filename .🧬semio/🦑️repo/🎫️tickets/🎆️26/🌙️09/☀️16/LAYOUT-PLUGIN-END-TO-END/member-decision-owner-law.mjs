import { readFileSync } from "node:fs";
import { strict as assert } from "node:assert";
import { DatabaseSync } from "node:sqlite";
const law=JSON.parse(readFileSync(new URL("member-decision-owner-law.json",import.meta.url),"utf8"));
const db=new DatabaseSync(":memory:");
try {
 db.exec("CREATE TABLE bound(parent TEXT,child TEXT,actor TEXT,tx TEXT,tool TEXT); CREATE TABLE candidate(parent TEXT,child TEXT,actor TEXT,tx TEXT,tool TEXT,held INTEGER,committed INTEGER); CREATE TABLE roles(role TEXT)");
 db.prepare("INSERT INTO bound VALUES(?,?,?,?,?)").run(law.bound.parentDocument,law.bound.childDocument,law.bound.actor,law.bound.transactionId,law.bound.transactionTool);
 const insert=db.prepare("INSERT INTO candidate VALUES(?,?,?,?,?,?,?)"),role=db.prepare("INSERT INTO roles VALUES(?)");
 const check=db.prepare(`SELECT count(*)=1 AS ok FROM bound b JOIN candidate c ON b.parent=c.parent AND b.child=c.child AND b.actor=c.actor AND b.tx=c.tx AND b.tool=c.tool WHERE c.held=1 AND c.committed=1 AND (SELECT count(*) FROM roles)=2 AND (SELECT count(*) FROM roles WHERE role=?)=1 AND (SELECT count(*) FROM roles WHERE role=?)=1`);
 for(const row of law.cases){db.exec("DELETE FROM candidate; DELETE FROM roles");insert.run(row.parentDocument,row.childDocument,row.actor,row.transactionId,row.transactionTool,+row.sourceHeld,+row.decisionCommitted);for(const r of row.roles)role.run(r);assert.equal(check.get("parent","child-genesis").ok===1,row.expect,row.name);}
 console.log(`SQLite verified ${law.cases.length} candidate-owner join cases`);
} finally {db.close();}
