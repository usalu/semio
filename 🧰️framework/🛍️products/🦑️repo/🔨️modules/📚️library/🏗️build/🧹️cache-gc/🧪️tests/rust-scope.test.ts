import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {cacheSelectedImagesV1} from "../⌨️command/🟦️.ts";
import {cacheLedgerV1} from "../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";

test("background temporary-area collection does not retire the whole Rust image",()=>{
 const rows=JSON.parse(readFileSync(new URL("./rust-scope.json",import.meta.url),"utf8")) as {name:string;areas:string[];background:string;rust:boolean}[],db=new Database(":memory:");
 try{for(const row of rows){const oracle=db.query("select case when ?2='1' and not exists(select 1 from json_each(?1) where value in ('rust','unit-cache','cargo-store')) then 0 else 1 end as rust").get(JSON.stringify(row.areas),row.background) as {rust:number};expect(Boolean(oracle.rust),row.name).toBe(row.rust);expect(cacheSelectedImagesV1(cacheLedgerV1(),new Set(row.areas),row.background).includes("rust"),row.name).toBe(row.rust);}expect(cacheSelectedImagesV1(cacheLedgerV1(),undefined,"1")).toEqual(["rust","dependencies","graph","products","tools","diagnostics","nx"]);expect(cacheSelectedImagesV1(cacheLedgerV1(),new Set(["rust-tmp","graph-inference"]),"1")).toEqual(["graph"]);}finally{db.close();}
});

