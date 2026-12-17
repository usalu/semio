/** 🧪 Test the backend-neutral reservation custody contract from language-neutral cases. */
import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {admitBackendV1,createCustodyV1} from "./worker-containment-contract-dec13.mjs";
const cases=JSON.parse(readFileSync(new URL("./worker-containment-cases-dec13.json",import.meta.url),"utf8"));
for(const row of cases.backends)test("admission: "+row.name,()=>expect(admitBackendV1(row.backend)).toBe(row.admit));
for(const row of cases.receipts)test("receipt: "+row.name,async()=>{
 let released=0;
 const owner=createCustodyV1({identity:{id:"job-a",generation:"one"},release:()=>released++});
 await owner.reconcile({observe:async()=>row.receipt,timeoutMs:100});
 expect(released).toBe(row.release?1:0);
 expect(owner.state()).toBe(row.release?"released":"owned");
});
test("timeout retains custody while an independent reservation releases",async()=>{
 let blocked=0,other=0;
 const a=createCustodyV1({identity:{id:"job-a",generation:"one"},release:()=>blocked++});
 const b=createCustodyV1({identity:{id:"job-b",generation:"one"},release:()=>other++});
 await a.reconcile({observe:()=>new Promise(()=>{}),timeoutMs:10});
 await b.reconcile({observe:async()=>({identity:{id:"job-b",generation:"one"},empty:true}),timeoutMs:100});
 expect([a.state(),blocked,b.state(),other]).toEqual(["owned",0,"released",1]);
});
test("late timeout result cannot release and retry can finish",async()=>{
 let finish, released=0;
 const owner=createCustodyV1({identity:{id:"job-a",generation:"one"},release:()=>released++});
 await owner.reconcile({observe:()=>new Promise(resolve=>finish=resolve),timeoutMs:10});
 finish({identity:{id:"job-a",generation:"one"},empty:true});
 await Promise.resolve();
 expect([owner.state(),released]).toEqual(["owned",0]);
 await owner.reconcile({observe:async()=>({identity:{id:"job-a",generation:"one"},empty:true}),timeoutMs:100});
 expect([owner.state(),released]).toEqual(["released",1]);
});
test("failed transfer retains custody; successful transfer owns the same reservation",async()=>{
 let released=0,accepted;
 const owner=createCustodyV1({identity:{id:"job-a",generation:"one"},release:()=>released++});
 expect(await owner.transfer(async()=>false)).toBe(false);
 expect(owner.state()).toBe("owned");
 expect(await owner.transfer(async claim=>{accepted=claim;return true;})).toBe(true);
 expect(owner.state()).toBe("transferred");
 expect(accepted.identity).toEqual({id:"job-a",generation:"one"});
 expect(released).toBe(0);
});

test("only the accepted transfer can reconcile the same reservation",async()=>{
 let rejected,accepted,released=0;
 const owner=createCustodyV1({identity:{id:"job-a",generation:"one"},release:()=>released++});
 await owner.transfer(async claim=>{rejected=claim;return false;});
 await owner.transfer(async claim=>{accepted=claim;return true;});
 expect(()=>rejected.reconcile({observe:async()=>null,timeoutMs:10})).toThrow("custody unavailable");
 await expect(owner.reconcile({observe:async()=>null,timeoutMs:10})).rejects.toThrow("custody unavailable");
 await accepted.reconcile({observe:async()=>({identity:{id:"job-a",generation:"one"},empty:true}),timeoutMs:100});
 expect([owner.state(),released]).toEqual(["released",1]);
});

test("timed out handoff cannot later seize custody",async()=>{
 let finish,claim,released=0;
 const owner=createCustodyV1({identity:{id:"job-a",generation:"one"},release:()=>released++});
 expect(await owner.transfer(value=>{claim=value;return new Promise(resolve=>finish=resolve);},10)).toBe(false);
 finish(true);await Promise.resolve();
 expect(()=>claim.reconcile({observe:async()=>null,timeoutMs:10})).toThrow("custody unavailable");
 expect(owner.state()).toBe("owned");
 await owner.reconcile({observe:async()=>({identity:{id:"job-a",generation:"one"},empty:true}),timeoutMs:100});
 expect(released).toBe(1);
});
