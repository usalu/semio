import {test,expect} from "bun:test";import Ajv from "ajv";import {Database} from "bun:sqlite";import law from "./timer-browser.fixture.json";import schema from "./timer-browser.schema.json";
test("owned browser timer agrees with independent SQLite lifecycle",async()=>{
 expect(new Ajv().validate(schema,law)).toBe(true);
 const {build}=await import("./timer-browser-stage");const item=[...build().values()][0];const js=new Bun.Transpiler({loader:"ts"}).transformSync(item.after).replace(/export\s*\{[^}]*\};?/g,"").replace(/export\s+/g,"");const {createActorTimers}=new Function(js+";return {createActorTimers}")();
 for(const row of law){
  const db=new Database(":memory:");db.run("create table timer(id integer primary key,state text not null)");let retired=false;const expected:string[]=[];const actual:string[]=[];const scheduled:{run:()=>void,live:boolean}[]=[];const releases:(()=>void)[]=[];
  const owner=createActorTimers({schedule:(run:()=>void)=>{const slot={run,live:true};scheduled.push(slot);return()=>{slot.live=false}}},()=>true,(id:bigint)=>{actual.push("delivered:"+id);return new Promise<void>(resolve=>releases.push(resolve))},(e:unknown)=>{throw e});
  for(const event of row.events){const [op,x]=event.split(":");const id=Number(x);
   if(op==="arm"){let exists=db.query("select state from timer where id=?").get(id);let ok=!retired&&!exists;if(ok)db.run("insert into timer values (?,?)",[id,"armed"]);expected.push(ok?"armed":"refused");actual.push(owner.tryArm({id:BigInt(id),afterMs:1,repeat:false}).kind)}
   else if(op==="cancel"){let v=db.query("select state from timer where id=?").get(id) as any;let status=retired?"retired":!v?"missing":v.state==="delivering"?"delivering":"cancelled";if(status==="cancelled")db.run("delete from timer where id=?",[id]);expected.push(status);actual.push(owner.cancel(BigInt(id)))}
   else if(op==="run"){for(const t of scheduled.splice(0)){if(t.live)t.run()}for(const r of db.query("select id from timer where state='armed' order by id").all() as any[]){expected.push("delivered:"+r.id);db.run("update timer set state='delivering' where id=?",[r.id])}}
   else if(op==="settle"){for(const release of releases.splice(0))release();await Promise.resolve();db.run("delete from timer where state='delivering'")}
   else if(op==="dispose"){retired=true;owner.dispose();db.run("delete from timer")}
  }
  expect(expected).toEqual(row.results);expect(actual).toEqual(expected);db.close();
 }
});

test("failed arm rolls back and duplicate live identities refuse cancellation",async()=>{
 const {build}=await import("./timer-browser-stage");const item=[...build().values()][0];const js=new Bun.Transpiler({loader:"ts"}).transformSync(item.after).replace(/export\s*\{[^}]*\};?/g,"").replace(/export\s+/g,"");const {createActorTimers}=new Function(js+";return {createActorTimers}")();
 const denied=createActorTimers({schedule:()=>{throw Error("capacity")}},()=>true,async()=>{},()=>{});expect(denied.tryArm({id:1n,afterMs:1,repeat:false}).kind).toBe("refused");expect(denied.pending()).toBe(0);expect(denied.cancel(1n)).toBe("missing");
 const jobs:Function[]=[];let finish!:()=>void;const owner=createActorTimers({schedule:(f:Function)=>{jobs.push(f);return()=>{}}},()=>true,()=>new Promise<void>(r=>finish=r),()=>{});expect(owner.tryArm({id:2n,afterMs:1,repeat:true}).kind).toBe("armed");jobs.shift()!();finish();await Promise.resolve();expect(owner.tryArm({id:2n,afterMs:1,repeat:false}).kind).toBe("armed");expect(owner.cancel(2n)).toBe("ambiguous");expect(owner.pending()).toBe(2);owner.dispose();
});

test("existing arm, repeat and dispose behavior stays equivalent",async()=>{
 const {build}=await import("./timer-browser-stage");const f=[...build().values()][0];const load=(source:string)=>{const js=new Bun.Transpiler({loader:"ts"}).transformSync(source).replace(/export\s*\{[^}]*\};?/g,"").replace(/export\s+/g,"");return new Function(js+";return {createActorTimers}")().createActorTimers};
 async function exercise(make:any){let events:string[]=[],jobs:{run:()=>void,live:boolean}[]=[];const owner=make({schedule:(run:()=>void)=>{const j={run,live:true};jobs.push(j);return()=>{j.live=false}}},()=>true,async(id:bigint)=>{events.push(String(id))},(e:unknown)=>{throw e});owner.arm({id:1n,afterMs:1,repeat:true});owner.arm({id:2n,afterMs:1,repeat:false});for(let i=0;i<2;i++){const batch=jobs.splice(0);for(const j of batch)if(j.live)j.run();await Promise.resolve()}let pending=owner.pending();owner.dispose();for(const j of jobs)if(j.live)j.run();await Promise.resolve();return {events,pending,remaining:owner.pending()}}
 expect(await exercise(load(f.after))).toEqual(await exercise(load(f.before)));
});
