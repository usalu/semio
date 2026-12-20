import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json";
import cases from "./🔣️.json";
import {acceptWardenReadyV1} from "../🟦️.ts";

test("readiness is closed and agrees with the independent SQLite decision",()=>{
 const valid=new Ajv().compile(schema.$defs.Ready),db=new Database(":memory:");
 const query=db.query("SELECT ?1 = ?2 AND ?3 = ?4 AND ?5 = ?6 AND ?7 = ?8 AND ?9 AND ?10 < ?11 AS accepted");
 for(const row of cases){
  expect(valid(row.ready),row.name).toBe(true);
  const oracle=query.get(row.ready.pid,row.pid,row.ready.parent,row.parent,row.ready.start,row.start,row.ready.code,row.code,row.live?1:0,row.now,row.deadline) as {accepted:number};
  expect(Boolean(oracle.accepted),row.name).toBe(row.expected);
  expect(acceptWardenReadyV1(row.ready,row),row.name).toBe(row.expected);
 }
 expect(valid({...cases[0]!.ready,extra:true})).toBe(false);
 expect(acceptWardenReadyV1({...cases[0]!.ready,extra:true},cases[0]!)).toBe(false);
 db.close();
});

test("the offer stays with the live child and exact lock until release is delivered",async()=>{
 const {createWardenOfferV1}=await import("../🟦️.ts");
 let live=true,callback:((error:Error|null)=>void)|undefined,sent:unknown,disconnected=false;
 const port={pid:20,live:()=>live,send:(message:unknown,done:(error:Error|null)=>void)=>{sent=message;callback=done;},disconnect:()=>{disconnected=true;}},owner={pid:10,start:"start-a"},code="0123456789abcdef",offer=createWardenOfferV1(port,owner,code,100);
 expect(offer.eligible(owner,code,1)).toBe(false);
 offer.receive(cases[0]!.ready);
 expect(offer.eligible(owner,code,1)).toBe(true);
 expect(offer.eligible({pid:10,start:"other"},code,1)).toBe(false);
 expect(offer.eligible(owner,"fedcba9876543210",1)).toBe(false);
 expect(offer.eligible(owner,code,100)).toBe(false);expect(offer.valid(owner,code,100)).toBe(false);
 live=false;expect(offer.eligible(owner,code,1)).toBe(false);expect(offer.valid(owner,code,1)).toBe(false);live=true;
 const evidence={pid:port.pid,parent:owner.pid,start:owner.start,code};
 offer.release();expect(sent).toEqual({kind:"warden-release-v1",...evidence});expect(offer.state()).toBe("sending");
 callback!(null);expect(offer.state()).toBe("sending");
 expect(offer.receive({kind:"warden-armed-v1",...evidence},1)).toBe(true);
 expect(offer.state()).toBe("sent");offer.cancel();expect(disconnected).toBe(true);expect(offer.eligible(owner,code,1)).toBe(false);
});

test("a late delivery cannot revive a cancelled handover",async()=>{
 const {createWardenOfferV1}=await import("../🟦️.ts");
 let callback:((error:Error|null)=>void)|undefined;
 const offer=createWardenOfferV1({pid:20,live:()=>true,send:(_message,done)=>{callback=done;},disconnect:()=>{}},{pid:10,start:"start-a"},"0123456789abcdef",100);
 offer.receive(cases[0]!.ready);offer.release();offer.cancel();callback!(null);
 expect(offer.state()).toBe("failed");expect(offer.eligible({pid:10,start:"start-a"},"0123456789abcdef",1)).toBe(false);
});

test("the spawned dummy child delivers readiness over its private IPC channel",async()=>{
 const {mkdtempSync,mkdirSync,writeFileSync}=await import("node:fs"),{tmpdir}=await import("node:os"),{join}=await import("node:path"),{fileURLToPath}=await import("node:url"),{spawnHostWardenSuccessorV1}=await import("../../🔁️loop/🟦️.ts");
 const directory=mkdtempSync(join(tmpdir(),"warden-ipc-test-")),owner={pid:process.pid,start:"fixture-start"},code="0123456789abcdef",deadline=Date.now()+1500;
 mkdirSync(join(directory,"warden"));writeFileSync(join(directory,"warden","lock.json"),JSON.stringify(owner));
 const offer=spawnHostWardenSuccessorV1({owner,code,deadline,directory,main:fileURLToPath(new URL("./child.ts",import.meta.url))});expect(offer).toBeDefined();
 while(Date.now()<deadline&&!offer!.eligible(owner,code,Date.now()))await Bun.sleep(10);
 expect(offer!.eligible(owner,code,Date.now())).toBe(true);offer!.release();
 while(Date.now()<deadline&&offer!.state()==="sending")await Bun.sleep(10);
 expect(offer!.state()).toBe("sent");offer!.cancel();
});
