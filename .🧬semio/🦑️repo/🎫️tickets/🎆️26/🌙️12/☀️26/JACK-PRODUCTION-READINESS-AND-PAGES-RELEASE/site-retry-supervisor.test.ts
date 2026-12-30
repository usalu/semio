import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./site-retry-supervisor.cases.json";
import {proveObservedSupervisorV1} from "./site-retry";
const id=(n:number)=>`20000101T000000000Z-${n}-aaaaaa`;
for(const c of cases)test(`observer supervisor ${c.name}`,()=>{
 const watcher={id:id(1),command:"watcher",state:"failed",exitCode:1,startedAtMs:1,finishedAtMs:10};
 const supervisor={id:id(2),command:"observer command",state:"finished",exitCode:0,startedAtMs:2,finishedAtMs:9};
 const native={id:id(3),command:"native",state:"finished",exitCode:0,startedAtMs:3,finishedAtMs:8};
 const start=(x:string)=>`Run ${x}: output and log are kept on this machine in /tmp`;
 const end=(x:string)=>`Run ${x} ended with exit code 0: done`;
 const marker="[jack-site-observer-start] "+JSON.stringify({request:"/request",requestSha256:"a".repeat(64),site:"/site"});let observerCommand="observer command";let log=[start(supervisor.id),marker,start(native.id),end(native.id),end(supervisor.id)].join("\n"),observerLog=[marker,start(native.id),end(native.id),JSON.stringify({receipt:"/receipt",runId:native.id,siteId:"0123456789abcdef"})].join("\n");
 switch(c.name){case "missing-start-marker":observerLog=observerLog.replace(marker,"");break;case "wrong-request-marker":observerLog=observerLog.replace("/request","/other");break;case "duplicate":log+=`\n${start(supervisor.id)}`;break;case "wrong-command":supervisor.command="other";break;case "failed-supervisor":supervisor.state="failed";supervisor.exitCode=1;break;case "outside-watcher":supervisor.finishedAtMs=11;break;case "native-outside":native.startedAtMs=1;break;case "wrong-receipt":observerLog=observerLog.replace("/receipt","/other");break;case "missing-native":log=[start(supervisor.id),end(supervisor.id)].join("\n");break}
 let valid=true;try{proveObservedSupervisorV1({watcher,watcherLog:log,records:[supervisor,native],observerLog,native,observerCommand,receiptPath:"/receipt",requestPath:"/request",requestSha256:"a".repeat(64),site:"/site",siteId:"0123456789abcdef"})}catch{valid=false}
 const db=new Database(":memory:");try{const row=db.query("SELECT ? = ? AND ? = 0 AND ? >= ? AND ? <= ? AND ? >= ? AND ? <= ? AS ok").get(supervisor.command,"observer command",supervisor.exitCode,supervisor.startedAtMs,watcher.startedAtMs,supervisor.finishedAtMs,watcher.finishedAtMs,native.startedAtMs,supervisor.startedAtMs,native.finishedAtMs,supervisor.finishedAtMs) as {ok:number};if(["exact","wrong-command","failed-supervisor","outside-watcher","native-outside"].includes(c.name))expect(Boolean(row.ok)).toBe(c.valid)}finally{db.close()}expect(valid).toBe(c.valid);
});
