import {readFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {createRequire} from "node:module";
import {strict as assert} from "node:assert";
import {DatabaseSync} from "node:sqlite";
const require=createRequire(import.meta.url),Ajv=require("ajv"),schema=JSON.parse(readFileSync(new URL("./MEMBER-SETTLED-LAW.schema.json",import.meta.url),"utf8")),law=JSON.parse(readFileSync(new URL("./MEMBER-SETTLED-LAW.json",import.meta.url),"utf8"));
const validate=new Ajv({strict:false}).compile(schema);assert.equal(validate(law),true,JSON.stringify(validate.errors));
const hash=value=>createHash("sha256").update(value).digest("hex"),db=new DatabaseSync(":memory:");
try {
 db.exec("CREATE TABLE bound(parent TEXT,child TEXT,actor TEXT,tx TEXT,tool TEXT,checkpoint TEXT,page TEXT);CREATE TABLE proposal(parent TEXT,child TEXT,actor TEXT,tx TEXT,tool TEXT,checkpoint TEXT,page TEXT,issued INTEGER,parent_hash TEXT,child_hash TEXT,decision INTEGER);CREATE TABLE roles(role TEXT);CREATE TABLE durable(parent_hash TEXT,child_hash TEXT,active INTEGER)");
 db.prepare("INSERT INTO bound VALUES(?,?,?,?,?,?,?)").run("root","child","actor","tx","create","checkpoint-a","page-a");
 const check=db.prepare("SELECT count(*)=1 AS ok FROM bound b JOIN proposal p ON b.parent=p.parent AND b.child=p.child AND b.actor=p.actor AND b.tx=p.tx AND b.tool=p.tool AND b.checkpoint=p.checkpoint AND b.page=p.page WHERE p.issued=1 AND p.decision=1 AND p.parent_hash=? AND p.child_hash=? AND (SELECT count(*) FROM roles)=2 AND (SELECT count(*) FROM roles WHERE role=?)=1 AND (SELECT count(*) FROM roles WHERE role=?)=1");
 for(const row of law.cases){
  const x={parent:"root",child:"child",actor:"actor",tx:"tx",tool:"create",checkpoint:"checkpoint-a",page:"page-a",issued:1,parentBytes:"neutral parent",childBytes:"neutral genesis",decision:1,roles:["parent","genesis"]};
  switch(row.mutation){case "foreign-parent":x.parent="other";break;case "foreign-child":x.child="other";break;case "foreign-actor":x.actor="other";break;case "foreign-transaction":x.tx="other";break;case "foreign-tool":x.tool="other";break;case "stale-checkpoint":x.checkpoint="old";break;case "foreign-page":x.page="other";break;case "unissued-child":x.issued=0;break;case "changed-parent-bytes":x.parentBytes+="!";break;case "changed-child-bytes":x.childBytes+="!";break;case "duplicate-role":x.roles=["parent","parent"];break;case "missing-decision":x.decision=0;break;}
  db.exec("DELETE FROM proposal;DELETE FROM roles;DELETE FROM durable");db.prepare("INSERT INTO proposal VALUES(?,?,?,?,?,?,?,?,?,?,?)").run(x.parent,x.child,x.actor,x.tx,x.tool,x.checkpoint,x.page,x.issued,hash(x.parentBytes),hash(x.childBytes),x.decision);for(const role of x.roles)db.prepare("INSERT INTO roles VALUES(?)").run(role);
  let result;if((row.trace.slice(0,4).join(",")!=="checkpoint,edge,genesis,decision"||row.trace[4]!=="append")||!check.get(hash("neutral parent"),hash("neutral genesis"),"parent","genesis").ok)result="preflight-refused";else if(["append-unknown","no-fsync"].includes(row.mutation)||row.trace[5]!=="fsync")result="durability-unknown";else if(row.trace[6]!=="replay")result="replay-refused";else {db.prepare("INSERT INTO durable VALUES(?,?,?)").run(hash(x.parentBytes),hash(x.childBytes),row.mutation==="retired"?0:1);const replayChild=row.mutation==="replay-changed-bytes"?"neutral genesis!":x.childBytes;result=db.prepare("SELECT count(*)=1 AS ok FROM durable WHERE parent_hash=? AND child_hash=? AND active=1").get(hash(x.parentBytes),hash(replayChild)).ok?"settled":"replay-refused";}
  assert.equal(result,row.expected,row.id);
 }
 console.log("Ajv and SQLite verified "+law.cases.length+" neutral settled decision cases");
} finally {db.close();}
