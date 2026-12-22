/** 🕰️ Contract: a worker that waits for its replica says what it waits for while it waits: who is missing which cursor and how long it will still wait, one line at the start and then at most one per five seconds or when the missing part changes; the client rule recognises the line; the detail is the one the refusal names afterwards.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {awaitCheckoutRevisionV1} from "../../🟦️.ts";
import rules from "../🔣️.json" with {type:"json"};
import {checkoutWaitLineV1,checkoutWaitReporterV1} from "../🟦️.ts";

const need={"g1-server":{segment:1489,bytes:1118600}};
test("the line names the missing cursors and the time left, and the rule of the state view reads its fields",()=>{
 const line=checkoutWaitLineV1({waitedMilliseconds:3200,leftMilliseconds:4800,detail:"g1-server 1489:1118600 > 1489:1106422"});
 expect(line).toBe("[replica] waiting 3s for the replica to reach the cut of the requester: g1-server 1489:1118600 > 1489:1106422 (5s left)");
 const match=new RegExp(rules.rule.pattern,"u").exec(line)!;
 expect(rules.rule.groups.map((_,index)=>match[index+1])).toEqual(["3","g1-server 1489:1118600 > 1489:1106422","5"]);
 expect(checkoutWaitLineV1({waitedMilliseconds:0,leftMilliseconds:8000,detail:"a\nb"})).not.toContain("\n");
 expect(rules.text.en).toContain("{detail}");expect(rules.text.de).toContain("{detail}");
});

test("a wait of eight seconds with a replica that never arrives writes the first line at once, one per five seconds, and refuses with the same detail",async()=>{
 let clock=0;const lines:string[]=[];
 const answer=await awaitCheckoutRevisionV1({replica:{origin:"g1-m15",cut:async()=>({"g1-server":{segment:1489,bytes:1106422}}),ready:async()=>({ready:true,detail:"ready"}),digest:()=>"d"},need,file:"f.ts",fileSha256:"d",waitMilliseconds:8000,pollMilliseconds:1000,now:()=>clock,sleep:async milliseconds=>{clock+=milliseconds;},onWait:checkoutWaitReporterV1(line=>lines.push(line),()=>clock)});
 expect(answer).toMatchObject({held:false,reason:"behind",detail:"g1-server 1489:1118600 > 1489:1106422"});
 expect(lines.length).toBe(2);
 expect(lines[0]).toBe("[replica] waiting 0s for the replica to reach the cut of the requester: g1-server 1489:1118600 > 1489:1106422 (8s left)");
 expect(lines[1]).toContain("waiting 5s");
});

test("a replica that arrives while waiting ends the wait with no further line; a zero wait writes none",async()=>{
 let clock=0,calls=0;const lines:string[]=[];
 const replica={origin:"g1-m15",cut:async()=>(++calls>=3?need:{"g1-server":{segment:1,bytes:1}}),ready:async()=>({ready:true,detail:"ready"}),digest:()=>"d"};
 expect(await awaitCheckoutRevisionV1({replica,need,file:"f.ts",fileSha256:"d",waitMilliseconds:8000,pollMilliseconds:1000,now:()=>clock,sleep:async milliseconds=>{clock+=milliseconds;},onWait:checkoutWaitReporterV1(line=>lines.push(line),()=>clock)})).toEqual({held:true});
 expect(lines.length).toBe(1);
 const quiet:string[]=[];
 await awaitCheckoutRevisionV1({replica:{...replica,cut:async()=>undefined},need,file:"f.ts",fileSha256:"d",waitMilliseconds:0,now:()=>0,onWait:facts=>quiet.push(facts.detail)});
 expect(quiet).toEqual([]);
});
