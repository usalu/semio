import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { resolve, join } from "node:path";
import { cargoLiveRecordSourcesV1 } from "../🟦️.ts";
import fixture from "./🧫️fixtures/source-origin.json";
test("source records map only proven snapshot files",()=>{const snapshot=resolve("snapshot"),live=resolve("live"),foreign=resolve("toolchain/file.rs"),db=new Database(":memory:");for(const row of fixture.cases){const source=row.source==="foreign"?foreign:join(snapshot,row.source),rows=row.rows.map(path=>({path:join(snapshot,path),kind:"file"}));const admitted=Boolean(db.query("select exists(select 1 from json_each(?) where value = ?)").values(JSON.stringify(rows.map(item=>item.path)),source)[0]![0]);if(row.expected==="refuse"){expect(admitted).toBe(false);expect(()=>cargoLiveRecordSourcesV1([source],snapshot,live,rows)).toThrow();}else expect(cargoLiveRecordSourcesV1([source],snapshot,live,rows)).toEqual([row.expected==="live"?join(live,row.source):foreign]);}db.close();});
