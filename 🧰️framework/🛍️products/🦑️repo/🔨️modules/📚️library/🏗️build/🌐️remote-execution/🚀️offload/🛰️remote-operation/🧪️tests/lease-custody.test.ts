import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./lease-custody.json" with {type:"json"};
import {parseCasLeaseHeaderV1} from "../../../../🗄️cas/📌️pins/🟦️.ts";
import {shipOffloadActionV1} from "../../📜️action/🟦️.ts";
import {runBoundedOffloadPhaseV1} from "../../🔌️client/🟦️.ts";
import type {RemoteExecutionContentV1} from "../../../🗄️content/🟦️.ts";

const spec={files:new Map<string,string>(),arguments:["program"],environment:[],outputPaths:[],seconds:1};
const deferred=()=>{let resolve!:()=>void;const promise=new Promise<void>(done=>resolve=done);return{promise,resolve};};
function store(options:{missing?:()=>Promise<void>;write?:()=>Promise<void>}={}){
 const held=new Set<string>(),released:string[]=[];
 const content:RemoteExecutionContentV1={has:async()=>false,missing:async(_i,digests,_s,intent)=>{held.add(intent!);await options.missing?.();return [...digests];},read:async()=>undefined,stream:async()=>undefined,write:async(_i,_d,_b,_s,intent)=>{await options.write?.();held.add(intent!);},readActionResult:async()=>undefined,writeActionResult:async()=>{},release:async(_i,_h,intent)=>{released.push(intent);held.delete(intent);}};
 return{content,held,released};
}
const ship=(content:RemoteExecutionContentV1,signal?:AbortSignal)=>shipOffloadActionV1({spec,content,instance:"fixture",platform:[],signal});

test("failed preparation releases its acquired lease",async()=>{
 const fake=store({missing:async()=>{throw Error("failed");}});await expect(ship(fake.content)).rejects.toThrow("failed");expect(fake.held.size).toBe(0);expect(fake.released).toHaveLength(1);
});

test("cancel returns promptly and late preparation relinquishes its lease",async()=>{
 const started=deferred(),finish=deferred(),released=deferred(),fake=store({missing:async()=>{started.resolve();await finish.promise;}}),original=fake.content.release!;
 const content={...fake.content,release:async(...args:Parameters<typeof original>)=>{await original(...args);released.resolve();}},cancel=new AbortController();
 const phase=runBoundedOffloadPhaseV1(signal=>ship(content,signal),{cancelled:cancel.signal,milliseconds:10000});await started.promise;cancel.abort();expect(await phase).toEqual({kind:"cancelled"});expect(fake.held.size).toBe(1);finish.resolve();await released.promise;expect(fake.held.size).toBe(0);expect(fake.released).toHaveLength(1);
});

test("identical concurrent actions have independent leases",async()=>{
 const fake=store(),first=await ship(fake.content),second=await ship(fake.content);if("declined" in first||"declined" in second)throw Error("unexpected decline");
 using db=new Database(":memory:");db.run("create table lease(holder text primary key)");for(const holder of fake.held){expect(parseCasLeaseHeaderV1(holder)).toBeDefined();db.run("insert into lease values (?)",[holder]);}
 const count=()=>Number((db.query("select count(*) as n from lease").get() as {n:number}).n);expect(fake.held.size).toBe(fixture.activeAfterAcquisitions);expect(count()).toBe(fake.held.size);await first.release();db.run("delete from lease where holder = ?",[fake.released[0]!]);expect(fake.held.size).toBe(fixture.activeAfterFirstRelease);expect(count()).toBe(fake.held.size);await second.release();db.run("delete from lease where holder = ?",[fake.released[1]!]);expect(fake.held.size).toBe(fixture.activeAfterSecondRelease);expect(count()).toBe(fake.held.size);expect(fake.released).toHaveLength(2);
});

test("late successful phase results are discarded exactly once",async()=>{
 const finish=deferred(),discarded=deferred(),controller=new AbortController();let releases=0;
 const phase=runBoundedOffloadPhaseV1(async()=>{await finish.promise;return{release:()=>{releases++;discarded.resolve();}};},{cancelled:controller.signal,milliseconds:10000,discard:value=>value.release()});
 controller.abort();expect(await phase).toEqual({kind:"cancelled"});finish.resolve();await discarded.promise;expect(releases).toBe(1);
});

test("failed parallel writes settle before the lease is released",async()=>{
 const started=deferred(),finish=deferred();let count=0;
 const fake=store({write:async()=>{if(count++===0){await started.promise;throw Error("write failed");}started.resolve();await finish.promise;}});
 let settled=false;const work=ship(fake.content).catch(()=>{settled=true;});await started.promise;await Promise.resolve();expect(fake.released).toHaveLength(0);expect(settled).toBe(false);finish.resolve();await work;expect(fake.held.size).toBe(0);expect(fake.released).toHaveLength(1);
});

test("releasing a live action twice releases its lease once",async()=>{
 const fake=store(),built=await ship(fake.content);if("declined" in built)throw Error("unexpected decline");await Promise.all([built.release(),built.release()]);expect(fake.released).toHaveLength(1);
});
