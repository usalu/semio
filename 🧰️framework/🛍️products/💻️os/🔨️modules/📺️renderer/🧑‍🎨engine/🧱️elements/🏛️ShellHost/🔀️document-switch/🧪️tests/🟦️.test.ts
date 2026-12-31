import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import { createDocumentSwitchesV1,documentSwitchAdmissionV1,coveredLoadV1,createOpeningStateV1 } from "../🟦️.ts";
import cases from "./cases.json" with {type:"json"};
import automatic from "./🫧️automatic/🔣️.json" with {type:"json"};
test("switch admission drops automatic focus loss but refuses deliberate actions",()=>{
 using db=new Database(":memory:");
 const oracle=db.query<{count:number},[string]>("select count(*) as count from json_each(?1) where json_extract(value,'$.admission')='refuse'");
 let refused=0;
 for(const row of automatic.inputs){const result=documentSwitchAdmissionV1({action:row.action,origin:"user",cancellation:false,args:row.args});expect<string>(result).toBe(row.admission);if(result==="refuse")refused++;}
 expect(refused).toBe(oracle.get(JSON.stringify(automatic.inputs))!.count);
});
test.each(cases)("$id", async row=>{
 const switches=createDocumentSwitchesV1();
 let first:ReturnType<typeof switches.begin>|undefined,finish:((loaded:boolean)=>void)|undefined,outcome:Promise<boolean>|undefined;
 for(const event of row.events){
  if(event==="start")first=switches.begin("Original");
  if(event==="track")finish=first!.track();
  if(event==="settle")outcome=first!.settled();
  if(event==="replace"){switches.begin("Current");first!.end();}
  if(event==="accept")finish!(true);
  if(event==="reject")finish!(false);
  if(event==="cancel")first!.cancel();
 }
 expect(await outcome).toBe(row.expected);
 using db=new Database(":memory:");
 expect(db.query(`select not exists(select 1 from json_each(?1) where value in ('reject','replace','cancel')) as success`).get(JSON.stringify(row.events))).toEqual({success:Number(row.expected)});
 if(row.events.includes("replace"))expect(switches.current()?.name).toBe("Current");
});
test("the loading cover keeps a selected file and releases it only after the load returns", async()=>{
 const waiting=Promise.withResolvers<void>();
 const history:string[]=[];
 const opening=createOpeningStateV1();
 opening.begin();
 const load=coveredLoadV1(createDocumentSwitchesV1(),async signal=>{expect(signal.aborted).toBe(false);await waiting.promise;history.push("loaded");});
 expect(opening.keep("openDroppedFiles",()=>history.push("open"))).toBe(true);
 expect(opening.keep("removeVertex",()=>history.push("danger"))).toBe(false);
 expect(history).toEqual([]);
 waiting.resolve();
 await load;
 opening.end();
 expect(history).toEqual(["loaded","open"]);
});
test("explicit cancel remains available during a document switch while camera ticks are dropped",()=>{
 expect(documentSwitchAdmissionV1({action:"undo",origin:"user",cancellation:true})).toBe("pass");
 expect(documentSwitchAdmissionV1({action:"setCamera",origin:"tick",cancellation:false})).toBe("drop");
 expect(documentSwitchAdmissionV1({action:"canvasPointerMove",origin:"tick",cancellation:false})).toBe("drop");
 expect(documentSwitchAdmissionV1({action:"remove",origin:"user",cancellation:false})).toBe("refuse");
});

test("replacing a covered choice never publishes a momentary uncovered state",()=>{
 const switches=createDocumentSwitchesV1();
 const states:(string|null)[]=[];
 switches.subscribe(()=>states.push(switches.current()?.name??null));
 const first=switches.begin("One");
 const next=switches.begin("Two");
 expect(first.signal.aborted).toBe(true);
 expect(states).toEqual(["One","Two"]);
 next.end();
 expect(states).toEqual(["One","Two",null]);
});
