import {expect,test} from "bun:test";
import {workerStateKeyV1} from "../../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};

const cases:readonly Readonly<{liveness:string;verdict:string|null;key:string}>[]=[
 {liveness:"ready",verdict:"retired",key:"readyRetired"},
 {liveness:"ready",verdict:"ok",key:"ready"},
 {liveness:"ready",verdict:null,key:"ready"},
 {liveness:"working",verdict:"retired",key:"working"},
 {liveness:"silent",verdict:"retired",key:"silent"}
];

test("only a ready worker whose tree verdict is retired is marked as a retired executing worker",()=>{
 for(const row of cases)expect(workerStateKeyV1({liveness:row.liveness,tree:row.verdict===null?null:{verdict:row.verdict}})).toBe(row.key);
 expect(workerStateKeyV1({liveness:"ready"})).toBe("ready");
});

test("every state key the board can print has both languages",()=>{
 const entry=(schema as unknown as {definitions:Record<string,{const?:Record<string,{en?:string;de?:string}>}>}).definitions;
 const found=Object.values(entry).map(row=>row.const?.["workers.state.readyRetired"]).find(value=>value!==undefined);
 expect(found?.en).toContain("retired");expect(found?.de).toContain("ausgemustert");
});
