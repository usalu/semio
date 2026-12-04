import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {assertCargoPreparedLockV1,CargoPreparationManifestChangedV1} from "../🔁️replan/🟦️.ts";
import fixture from "./🔣️lock-replan.json" with {type:"json"};

test("a changed locked-fetch input requests bounded preparation replan",()=>{const db=new Database(":memory:");try{for(const row of fixture){const result=db.query("SELECT ?1 IS NOT ?2 AS changed").get(row.before,row.after) as {changed:number};expect(Boolean(result.changed)).toBe(row.changed);if(row.changed)expect(()=>assertCargoPreparedLockV1("/Cargo.lock",row.before,row.after)).toThrow(CargoPreparationManifestChangedV1);else expect(()=>assertCargoPreparedLockV1("/Cargo.lock",row.before,row.after)).not.toThrow();}}finally{db.close();}});
