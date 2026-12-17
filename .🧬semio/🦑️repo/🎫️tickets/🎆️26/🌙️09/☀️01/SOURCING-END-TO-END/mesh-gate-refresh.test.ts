import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {possibleCollectorsV1} from "./mesh-gate-refresh-dec17.mjs";

test("collector census matches independent SQLite cases",()=>{
 const cases=[{line:"101 bun /x/fleet/entry/gate/🟨️.mjs collect",pid:101,active:1},{line:"102 bun /x/fleet/mesh/mesh.mjs gate local",pid:102,active:1},{line:"103 bun /x/fleet/mesh/mesh.mjs serve",pid:103,active:0},{line:"104 bun /x/fleet/entry/gate/🟨️.mjs status",pid:104,active:0}];
 const db=new Database(":memory:");for(const row of cases){const expected=db.query("select (instr(?1, '/fleet/entry/gate/🟨️.mjs') > 0 and instr(?1, ' collect') > 0) or (instr(?1, '/fleet/mesh/mesh.mjs') > 0 and (instr(?1, ' gate') > 0 or instr(?1, ' collect') > 0)) as active").get(row.line) as {active:number};expect(expected.active).toBe(row.active);expect(possibleCollectorsV1(row.line,999)).toEqual(expected.active?[row.pid]:[]);expect(possibleCollectorsV1(row.line,row.pid)).toEqual([]);}db.close();
});
