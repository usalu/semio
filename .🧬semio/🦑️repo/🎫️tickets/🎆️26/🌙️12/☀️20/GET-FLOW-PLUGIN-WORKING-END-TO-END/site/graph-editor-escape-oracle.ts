import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {readFileSync} from "node:fs";
import {strict as assert} from "node:assert";
const read=(p:string)=>JSON.parse(readFileSync(new URL(p,import.meta.url),"utf8"));
const cases=read("./graph-editor-escape-cases.json"), validate=new Ajv().compile(read("./graph-editor-escape-schema.json"));
assert(validate(cases),JSON.stringify(validate.errors));
const db=new Database(":memory:");
const q=db.query("SELECT (?1 != 'Escape' AND NOT ?2) AS commit_value, (?1 != 'blur' AND NOT ?2) AS return_focus");
for(const row of cases){const result=q.get(row.event,+row.composing) as {commit_value:number,return_focus:number};assert.equal(!!result.commit_value,row.commit);assert.equal(!!result.return_focus,row.focus)}
db.close();console.log(`${cases.length} editor events matched SQLite`);
