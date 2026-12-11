import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {join} from "node:path";
import {Database} from "bun:sqlite";
test("component fixture independently checks header, extent and SHA",()=>{
 const bytes=readFileSync(join(process.cwd(),"🧰️framework/🛍️products/💻️os/🔨️modules/🏃️run/📦️components/🧫️component.wasm")), hash=(v:Uint8Array)=>createHash("sha256").update(v).digest("hex"),db=new Database(":memory:");
 try { const row=db.query("select length(?1) size, hex(substr(?1,1,8)) header").get(bytes); expect(row).toEqual({size:8,header:"0061736D0D000100"}); expect(hash(bytes)).toBe("24eaf3439a60c96764c4f2c92a0a81b52bd4fe5d5b91f090184a0f6486b1bf29"); const corrupt=Buffer.from(bytes);corrupt[7]^=1;expect(hash(corrupt)).not.toBe(hash(bytes));expect(hash(Buffer.concat([bytes,Buffer.from([0])]))).not.toBe(hash(bytes)); } finally {db.close();}
});

test("component progress fixture has ordered bounded endpoints",()=>{
 const path=join(process.cwd(),"🧰️framework/🛍️products/💻️os/🔨️modules/🏃️run/📦️components/🧫️progress.json"),fixture=JSON.parse(readFileSync(path,"utf8")),db=new Database(":memory:");
 try { const row=db.query("select count(*) n, min(json_extract(value, '$[0]')) lo, max(json_extract(value, '$[0]')) hi, min(json_extract(value, '$[1]')) total from json_each(?1,'$.events')").get(JSON.stringify(fixture)); expect(row).toEqual({n:2,lo:0,hi:fixture.total,total:fixture.total}); } finally {db.close();}
});
