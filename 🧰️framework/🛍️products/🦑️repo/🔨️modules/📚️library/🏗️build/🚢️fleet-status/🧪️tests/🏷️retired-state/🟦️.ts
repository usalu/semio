import {expect,test} from "bun:test";
import {workerStateKeyV1,workerWithheldTextV1} from "../../🟦️.ts";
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

test("a ready worker with a degraded record is marked degraded and names what it withholds, in both languages",()=>{
 const degraded={stage:"native",capabilitiesWithheld:["tools","cargo"]};
 expect(workerStateKeyV1({liveness:"ready",degraded})).toBe("readyDegraded");
 expect(workerStateKeyV1({liveness:"ready",degraded:null})).toBe("ready");
 expect(workerStateKeyV1({liveness:"working",degraded})).toBe("working");
 expect(workerStateKeyV1({liveness:"ready",tree:{verdict:"retired"},degraded})).toBe("readyRetired");
 expect(workerWithheldTextV1({degraded})).toBe("tools, cargo");
 expect(workerWithheldTextV1({})).toBe("");
 const messages=(schema as unknown as {definitions:Record<string,{const?:Record<string,{en?:string;de?:string}>}>}).definitions.Messages!.const!["workers.state.readyDegraded"]!;
 expect(messages.en).toContain("{withheld}");expect(messages.de).toContain("{withheld}");expect(messages.de).toContain("eingeschränkt");
});
