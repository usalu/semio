/** 🚱️ A host sample that could not be refreshed refuses admission. */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {unavailableHostSampleV1} from "../../📏️decision/🟦️.ts";
import fixture from "../🕰️stale-sample/🧫️fixtures/🔣️.json" with {type:"json"};
test("failed host refresh preserves the measured sample and refuses admission",()=>{
 const db=new Database(":memory:");try{for(const pressure of ["normal","warn","critical"] as const){const host={...fixture.host,pressure};const actual=unavailableHostSampleV1(host as never);const expected=db.query("select 'critical' as pressure, 'partial' as counters").get();expect(actual).toEqual({...host,...expected});}}finally{db.close();}
});
