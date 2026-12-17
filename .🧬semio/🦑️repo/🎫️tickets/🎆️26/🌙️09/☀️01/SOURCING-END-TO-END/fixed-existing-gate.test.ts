import{test,expect}from"bun:test";
import{Database}from"bun:sqlite";
import{requireNativeFixedExistingStateV1}from"../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧱️fixed/🟦️.ts";
import fixture from"./fixed-existing-gate.json" with{type:"json"};
test("existing-only fixed state refuses birth, as SQLite confirms",()=>{const db=new Database(":memory:");try{for(const row of fixture.cases){const oracle=db.query("select ?1 in (\x27inactive\x27,\x27mounted\x27) as allowed").get(row.state) as {allowed:number};expect(Boolean(oracle.allowed)).toBe(row.allowed);if(row.allowed)expect(()=>requireNativeFixedExistingStateV1(row.state as never)).not.toThrow();else expect(()=>requireNativeFixedExistingStateV1(row.state as never)).toThrow();}}finally{db.close();}});
