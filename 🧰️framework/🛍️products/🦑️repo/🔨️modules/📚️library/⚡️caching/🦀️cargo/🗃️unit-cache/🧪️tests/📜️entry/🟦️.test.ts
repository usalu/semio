import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./🔣️.json" with {type:"json"};
import {runUnitCacheMainV1} from "../../📜️script.ts";
import {uploaderSpawnOptionsV1} from "../../🛰️fleet/📤️uploader/🟦️.ts";
test("unit-cache entry loads and detached upload ownership matches the fixture",()=>{const db=new Database(":memory:");try{const options=uploaderSpawnOptionsV1("/unused",{}),row=db.query("select ?1=1 and ?2=\"ignore\" and ?3=1 as accepted").get(Number(options.detached),options.stdio,Number(options.windowsHide)) as {accepted:number};expect(typeof runUnitCacheMainV1).toBe("function");expect({detached:options.detached,stdio:options.stdio,windowsHide:options.windowsHide}).toEqual(fixture);expect(row.accepted).toBe(1);}finally{db.close();}});
