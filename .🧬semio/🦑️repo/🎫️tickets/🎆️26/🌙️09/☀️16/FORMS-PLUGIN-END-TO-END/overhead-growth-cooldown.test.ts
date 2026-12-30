import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import rows from "./overhead-growth-cooldown.json";
import {skipOverheadGrowthV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/⏱️overhead-cooldown/🟦️.ts";
test("bounded comparable denial agrees with SQLite and neutral cases",()=>{const db=new Database(":memory:");try{const q=db.query("select ?1 is not null and ?2 >= ?1 and ?2 - ?1 < ?3 and ?4 = ?5 and ?6 >= ?7 as skip");for(const r of rows){const o=q.get(r.denied?.at??null,r.now,r.cooldown,r.allowance,r.denied?.allowance??null,r.extra,r.denied?.extra??null) as {skip:number};expect(Boolean(o.skip),r.name).toBe(r.skip);expect(skipOverheadGrowthV1(r.denied,r.now,r.allowance,r.extra,r.cooldown),r.name).toBe(r.skip)}}finally{db.close()}});
