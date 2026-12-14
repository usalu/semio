import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import fixture from "./bounded-one-shot-contract.json";

test("bounded one-shot declarations refuse absent owners and forward the original editor input",()=>{
 const base=join(process.cwd(),"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration"),db=new Database(":memory:");
 try { for(const row of fixture.cases){const source=readFileSync(join(base,row.owner),"utf8"),body=source.match(/fn bounded_one_shot_reduce\([\s\S]*?\n    \}/u)?.[0]??"";const oracle=db.query("SELECT instr(?1, ?2) > 0 AS present").get(body,row.expected) as {present:number};expect(Boolean(oracle.present),row.owner).toBe(true);expect(body.includes(row.expected),row.owner).toBe(true);} } finally {db.close();}
});
