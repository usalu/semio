import{expect,test}from"bun:test";
import cases from"./🧊️frozen.json"with{type:"json"};
import{cargoFrozenLockCommandV1,cargoLockCommandV1}from"../🟦️.ts";

test("only offline locked metadata and lockfile commands receive their respective classifications",()=>{
 for(const row of cases){
  expect(cargoFrozenLockCommandV1(row.args),JSON.stringify(row.args)).toBe(row.frozen);
  expect(cargoLockCommandV1(row.args),JSON.stringify(row.args)).toBe(row.lock);
 }
});
