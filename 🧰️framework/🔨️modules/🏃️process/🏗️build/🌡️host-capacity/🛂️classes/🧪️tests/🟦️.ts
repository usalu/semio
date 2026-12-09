/** 🛂️ Contract of the priority classes and the placement charge: a job placed on a fleet worker reserves only its measured client here (five `exec` grants of 3000 MB declared, 0 MB observed, no longer starve a 512 MB gate), a land gate is served ahead of every agent and background waiter and suspends the youngest non-land grants only when that admits it; every rule equals the independent Python model.
 * @see ../🧬️schema/🔣️.json
 * @see ./🐍️oracle/🐍️.py */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import schema from "../🧬️schema/🔣️.json";
import {HOST_CLASSES_POLICY_V1,describeLandSuspensionV1,describeRemoteChargeV1,landSuspensionV1,orderByClassV1,placedChargeMegabytesV1,type PlacedGrantV1} from "../🟦️.ts";
import vectors from "./🧫️fixtures/🎯️vectors/🔣️.json";

const oracle=fileURLToPath(new URL("./🐍️oracle/🐍️.py",import.meta.url));
const python=(rule:string,cases:unknown[]):any[]=>{const result=spawnSync(process.env.SEMIO_TEST_PYTHON_BINARY??Bun.which("python3")??"python3",["-I",oracle],{input:JSON.stringify({rule,cases}),encoding:"utf8",maxBuffer:1<<26});expect(result.status,result.stderr).toBe(0);return JSON.parse(result.stdout);};
let seed=1207;const next=(limit:number)=>{seed=(seed*1103515245+12345)%2147483648;return Math.floor(seed/2147483648*limit);};
const grant=(id:string,over:Partial<PlacedGrantV1>={}):PlacedGrantV1=>({id,priorityClass:"agent",placement:"local",reservedMegabytes:3000,measuredMegabytes:null,admittedAtMs:1,...over});

test("the vocabulary is the enums of the schema",()=>{
 expect(schema.definitions.PriorityClass.enum).toEqual(["land","agent","background"]);
 expect(schema.definitions.Placement.enum).toEqual(["local","remote"]);
});

test("every rule equals the shared vectors the independent Python model computed",()=>{
 for(const row of vectors.charge)expect(placedChargeMegabytesV1(row.case as never),JSON.stringify(row.case)).toBe(row.expected);
 for(const row of vectors.order)expect(orderByClassV1(row.case.waiters as never).map(each=>each.id),JSON.stringify(row.case)).toEqual(row.expected);
 for(const row of vectors.suspend)expect(landSuspensionV1(row.case.need,row.case.spare,row.case.grants as never),JSON.stringify(row.case)).toEqual(row.expected as never);
});

test("the rules equal the Python model on 400 freshly generated cases",()=>{
 const classes=["land","agent","background"] as const,places=["local","remote"] as const;
 const draw=(at:number):PlacedGrantV1=>({id:`g${at}`,priorityClass:classes[next(3)]!,placement:places[next(2)]!,reservedMegabytes:[0,512,3000,3649][next(4)]!,measuredMegabytes:[null,0,12,100,4000][next(5)]!,admittedAtMs:next(5)});
 const cases=Array.from({length:400},()=>({need:[256,512,4096][next(3)]!,spare:next(3600)-3000,grants:Array.from({length:next(12)},(_,at)=>draw(at))}));
 const answer=python("suspend",cases);
 cases.forEach((row,at)=>expect(landSuspensionV1(row.need,row.spare,row.grants)).toEqual(answer[at]));
 const charges=cases.flatMap(row=>row.grants);
 const chargeAnswer=python("charge",charges);
 charges.forEach((row,at)=>expect(placedChargeMegabytesV1(row)).toBe(chargeAnswer[at]));
});

test("remote-placed grants do not reduce the local spare: five exec grants of 3000 MB declared count 64 MB each",()=>{
 const grants=Array.from({length:5},(_,at)=>grant(`exec${at}`,{placement:"remote"}));
 const charged=grants.reduce((sum,each)=>sum+placedChargeMegabytesV1(each),0);
 expect(charged).toBe(5*HOST_CLASSES_POLICY_V1.clientFootprintFloorMegabytes);
 expect(placedChargeMegabytesV1(grant("l",{placement:"local"}))).toBe(3000);
 expect(placedChargeMegabytesV1(grant("r",{placement:"remote",measuredMegabytes:900}))).toBe(900);
 expect(placedChargeMegabytesV1(grant("r",{placement:"remote",measuredMegabytes:9000}))).toBe(3000);
});

test("a land gate is served ahead of agent and background waiters whatever their age",()=>{
 const order=orderByClassV1([{id:"a",priorityClass:"agent",arrivedAtMs:1},{id:"b",priorityClass:"background",arrivedAtMs:0},{id:"g",priorityClass:"land",arrivedAtMs:9},{id:"a2",priorityClass:"agent",arrivedAtMs:2}]);
 expect(order.map(each=>each.id)).toEqual(["g","a","a2","b"]);
});

test("a land gate suspends the youngest non-land grants only when that admits it, never a land grant, at most the limit",()=>{
 const grants=[grant("old",{admittedAtMs:1}),grant("mid",{admittedAtMs:2}),grant("new",{admittedAtMs:3}),grant("train",{priorityClass:"land",admittedAtMs:4})];
 expect(landSuspensionV1(512,600,grants)).toEqual({ids:[],freedMegabytes:0});
 expect(landSuspensionV1(512,100,grants)).toEqual({ids:["new"],freedMegabytes:3000});
 expect(landSuspensionV1(4000,100,grants)).toEqual({ids:["new","mid"],freedMegabytes:6000});
 expect(landSuspensionV1(20000,100,grants)).toEqual({ids:[],freedMegabytes:0});
 expect(landSuspensionV1(512,100,[grant("train",{priorityClass:"land"})])).toEqual({ids:[],freedMegabytes:0});
});

test("the words name the gate, the grants and the remote charge in English and German",()=>{
 const result={ids:["new"],freedMegabytes:3000};
 expect(describeLandSuspensionV1("en","B024754",512,100,result,3000)).toBe("land gate B024754 needs 512 MB and 100 MB are free: suspending 1 younger grant(s) (new) to make 3000 MB");
 expect(describeLandSuspensionV1("de","B024754",512,100,result,3000)).toBe("Land-Schranke B024754 braucht 512 MB, 100 MB sind frei: 1 jüngere Zusage(n) (new) werden angehalten, das schafft 3000 MB");
 expect(describeLandSuspensionV1("en","g",512,100,{ids:[],freedMegabytes:0},40)).toBe("land gate g needs 512 MB, 100 MB are free and the grants it may suspend hold only 40 MB: nothing is suspended");
 expect(describeRemoteChargeV1("de","cBNSHZ",64,3000)).toBe("cBNSHZ läuft auf einem Flottenrechner: dieser Rechner reserviert seinen Client mit 64 MB, nicht die angegebenen 3000 MB");
});
