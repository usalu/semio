/** 🛎️ Contract: the graph service host books `serve` for its lifetime and `rebuild` around every plan it computes: before a plan the build memory is taken back, after it (whatever its outcome) the grant only serves again, and a host without a capacity port plans unchanged.
 * @see ../../🏛️service/🌐️host/🟨️.mjs `withServiceCapacityV1` */
import {expect,test} from "bun:test";
import {startServiceCapacityV1,withServiceCapacityV1} from "../../🏛️service/🌐️host/🟨️.mjs";

const recorder=(refuse=false)=>{const log:string[]=[];return{log,capacity:{ready:Promise.resolve(),serve:async()=>{log.push("serve");return true;},rebuild:async(signal?:AbortSignal)=>{log.push(signal===undefined?"rebuild":"rebuild+signal");return true;}},planner:{plan:async(input:{signal?:AbortSignal;value:number})=>{log.push("plan");if(refuse)throw new Error("refused");return input.value*2;}}};};

test("a plan runs between rebuild and serve and returns its answer",async()=>{
 const {log,capacity,planner}=recorder(),signal=new AbortController().signal;
 expect(await withServiceCapacityV1(planner,capacity).plan({value:21,signal})).toBe(42);
 expect(log).toEqual(["rebuild+signal","plan","serve"]);
});

test("a failing plan still gives the build memory back to serving and rethrows",async()=>{
 const {log,capacity,planner}=recorder(true);
 await expect(withServiceCapacityV1(planner,capacity).plan({value:1})).rejects.toThrow("refused");
 expect(log).toEqual(["rebuild","plan","serve"]);
});

test("a refusing capacity port never blocks the plan",async()=>{
 const {log,planner}=recorder();
 const capacity={ready:Promise.resolve(),serve:async()=>{throw new Error("gone");},rebuild:async()=>{throw new Error("gone");}};
 expect(await withServiceCapacityV1(planner,capacity).plan({value:2})).toBe(4);expect(log).toEqual(["plan"]);
});

test("a host without a capacity port plans on the planner itself",()=>{
 const {planner}=recorder();expect(withServiceCapacityV1(planner,undefined)).toBe(planner);
});

test("the service serves once its grant is admitted, never before",async()=>{
 const log:string[]=[];let admit=()=>{};const ready=new Promise<void>(done=>{admit=done;});
 const started=startServiceCapacityV1({ready,serve:async()=>{log.push("serve");return true;},rebuild:async()=>true});
 await Promise.resolve();expect(log).toEqual([]);admit();await started;expect(log).toEqual(["serve"]);
});

test("a grant that is never admitted leaves the service without a serving mark and without an error",async()=>{
 await startServiceCapacityV1({ready:Promise.reject(new Error("cancelled")),serve:async()=>true,rebuild:async()=>true});
});
