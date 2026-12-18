import {strict as assert} from "node:assert";
import {Database} from "bun:sqlite";
import fixture from "./🔣️.json" with {type:"json"};
import {progressOutputV1} from "../🟦️.ts";
const output:string[]=[],accept=progressOutputV1(text=>output.push(text));
const db=new Database(":memory:");db.run("create table last (phase text primary key, text text not null)");
for(const row of fixture.cases){const before=output.length;accept(row.phase,row.text,row.observed);const previous=db.query("select text from last where phase=?").get(row.phase) as {text:string}|null;const expected=row.phase!=="slice"||row.observed||previous?.text!==row.text;db.query("insert into last values (?,?) on conflict(phase) do update set text=excluded.text").run(row.phase,row.text);assert.equal(output.length>before,row.write);assert.equal(output.length>before,expected)}
assert.deepEqual(output,["waiting","waiting","waiting","progress","waiting","fault","fault"]);db.close();console.log("progress output vectors and SQLite oracle passed");
