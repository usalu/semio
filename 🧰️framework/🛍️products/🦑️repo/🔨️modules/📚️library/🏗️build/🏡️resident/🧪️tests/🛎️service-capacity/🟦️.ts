/** 🛎️ Contract: the graph service host books `serve` for its lifetime and `rebuild` around every plan it computes: before a plan the build memory is taken back, after it (whatever its outcome) the grant only serves again, and a host without a capacity port plans unchanged.
 * @see ../../🏛️service/🌐️host/🟨️.mjs `withServiceCapacityV1` */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {startServiceCapacityV1,withServiceCapacityV1} from "../../🏛️service/🌐️host/🟨️.mjs";
import cancellation from "./🔣️cancel.json" with {type:"json"};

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

test("cancelling a rebuild does not start the planner and restores serving",async()=>{
 const events:string[]=[],controller=new AbortController();let waiting=()=>{};
 const ready=new Promise<void>(resolve=>{waiting=resolve;});
 const capacity={rebuild:async(signal:AbortSignal)=>{events.push("rebuild");waiting();await new Promise<void>((_resolve,reject)=>signal.addEventListener("abort",()=>reject(signal.reason),{once:true}));},serve:async()=>{events.push("serve");}};
 const planner={plan:async()=>{events.push("plan");}};
 const result=withServiceCapacityV1(planner,capacity).plan({signal:controller.signal});
 await ready;controller.abort(new Error(cancellation.cancelReason));
 await expect(result).rejects.toThrow(cancellation.cancelReason);
 expect(events).toEqual(cancellation.expectedEvents);
 const db=new Database(":memory:");try{const row=db.query("SELECT sum(value = 'plan') AS plans, sum(value = 'serve') AS serves FROM json_each(?)").get(JSON.stringify(events)) as {plans:number;serves:number};expect(row).toEqual({plans:0,serves:1});}finally{db.close();}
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
