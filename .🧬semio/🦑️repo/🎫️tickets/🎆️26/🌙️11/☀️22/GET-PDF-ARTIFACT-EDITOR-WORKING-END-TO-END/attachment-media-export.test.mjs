import {createRequire} from "node:module";import {readFile} from "node:fs/promises";import {DatabaseSync} from "node:sqlite";import assert from "node:assert/strict";
const require=createRequire(import.meta.url),Ajv=require("ajv"),read=async p=>JSON.parse(await readFile(new URL(p,import.meta.url),"utf8"));
const cases=await read("./attachment-media-export-cases.json"),schema=await read("./attachment-media-export.schema.json"),valid=new Ajv({strict:false}).compile(schema);assert.ok(valid(cases),JSON.stringify(valid.errors));
const decide=x=>!x.document||!x.revision||!x.instance||!x.selector||!x.unique||x.bytes>134217728?"refuse":x.cancel?"cancel":"deliver";
const db=new DatabaseSync(":memory:");db.exec("create table c(id text,bytes int,doc int,rev int,inst int,sel int,uniq int,cancel int,expected text)");
for(const x of cases.cases)db.prepare("insert into c values(?,?,?,?,?,?,?,?,?)").run(x.id,x.bytes,x.document,x.revision,x.instance,x.selector,x.unique,x.cancel,x.expected);
for(const row of db.prepare("select id,expected,case when doc=0 or rev=0 or inst=0 or sel=0 or uniq=0 or bytes>134217728 then 'refuse' when cancel>0 then 'cancel' else 'deliver' end actual from c").all()){assert.equal(row.actual,row.expected,row.id);assert.equal(decide(cases.cases.find(x=>x.id===row.id)),row.expected,row.id)}
console.log("13 neutral admission/terminal cases; AJV and SQLite oracle passed");
