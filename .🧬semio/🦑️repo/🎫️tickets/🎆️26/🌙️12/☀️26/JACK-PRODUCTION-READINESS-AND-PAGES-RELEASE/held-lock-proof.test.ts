import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./held-lock-cases.json";
import {awaitHeldChildV1,proveHeldLockRecordV1} from "./held-lock-proof";
const id="20261229T170000000Z-10-abcdef",args=["stage","lock","lz"],command=["repo",...args].join(" ");
for(const row of cases)test(row.case,()=>{
 const record={id,pid:row.pid,command:row.match?command:"repo other",state:row.state,exitCode:row.code,startedAtMs:1,finishedAtMs:2,capture:{stdout:{completeness:"complete"},stderr:{completeness:"complete"}}};
 const log=row.missing?"error: no matching package named `"+row.missing+"` found":"";
 let value:ReturnType<typeof proveHeldLockRecordV1>|undefined;try{value=proveHeldLockRecordV1({id,pid:row.expectedPid,exit:row.childCode,record,args,log})}catch{}
 const db=new Database(":memory:"),result=db.query("select ? = ? and ? = ? and ? = ? and ((? = 0 and ? = ?) or (? > 0 and ? in (?,?))) as ok").get(row.pid,row.expectedPid,record.command,command,row.code,row.childCode,row.code,row.state,"finished",row.code,row.state,"failed","cancelled") as {ok:number};db.close();
 expect(Boolean(result.ok)).toBe(row.valid);expect(Boolean(value)).toBe(row.valid);if(row.missing&&value)expect(value.missingPackage).toBe(row.missing);
});
test("partial output is not authenticated",()=>expect(()=>proveHeldLockRecordV1({id,pid:42,exit:0,args,log:"",record:{id,pid:42,command,state:"finished",exitCode:0,startedAtMs:1,finishedAtMs:2,capture:{stdout:{completeness:"partial"},stderr:{completeness:"complete"}}}})).toThrow());

test("stream failure cancels and settles before reporting",async()=>{let finish!:(code:number)=>void,kills=0,settled=false;const exited=new Promise<number>(resolve=>{finish=resolve}).then(code=>{settled=true;return code});const child={exited,kill:(signal:"SIGINT")=>{expect(signal).toBe("SIGINT");kills++;finish(130)}};await expect(awaitHeldChildV1(child,[Promise.reject(Error("stream failed")),Promise.resolve()])).rejects.toThrow("stream failed");expect(kills).toBe(1);expect(settled).toBe(true)});
test("terminal child is settled without a redundant signal",async()=>{let kills=0;expect(await awaitHeldChildV1({exited:Promise.resolve(1),kill:()=>{kills++}},[Promise.resolve()])).toBe(1);expect(kills).toBe(0)});
