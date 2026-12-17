import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./🔣️.json";
import {createWorkerPropertyRefreshV1,workerPropertyBaseV1} from "../🟦️.ts";

test("worker property renewal coalesces, preserves unrelated properties and retries failed registration",async()=>{
 const stop=new AbortController(),wait=Promise.withResolvers<void>();let selected=[...fixture.base,fixture.process,fixture.deadline],current=fixture.base,published=JSON.stringify(current),reads=0,registrations=0,failed=false;
 const owner=createWorkerPropertyRefreshV1({signal:stop.signal,read:async()=>{reads++;if(reads===1)await wait.promise;return selected;},apply:value=>{current=[...value];},published:()=>published,register:async()=>{registrations++;if(failed)throw Error("offline");published=JSON.stringify(current);}});
 const first=owner.refresh(),second=owner.refresh();expect(first).toBe(second);wait.resolve();await first;expect(reads).toBe(1);expect(registrations).toBe(1);expect(current).toEqual(selected);
 await owner.refresh();expect(registrations).toBe(1);selected=[...fixture.base];failed=true;await expect(owner.refresh()).rejects.toThrow();expect(current).toEqual(fixture.base);failed=false;await owner.refresh();expect(registrations).toBe(3);
 const db=new Database(":memory:");try{expect((db.query("select count(*) as n from json_each(?) where json_extract(value,'$.value')='tools'").get(JSON.stringify(current)) as {n:number}).n).toBe(1);}finally{db.close();}
 stop.abort();await expect(owner.refresh()).rejects.toThrow();await owner.settled();
});

test("renewal identifies only the final checkout suffix and keeps all earlier properties",()=>{
 const marker={name:"checkout-format",value:"v1"},base=[{name:"OSFamily",value:"linux"},{name:"semio-operation",value:"custom"}],suffix=[marker,...fixture.base,fixture.process,fixture.deadline],names=["semio-operation","semio-process-matrix-until"];
 expect(workerPropertyBaseV1([...base,...suffix],marker,names)).toEqual(base);expect(workerPropertyBaseV1([...base,...suffix,{name:"foreign",value:"x"}],marker,names)).toBeUndefined();expect(workerPropertyBaseV1(base,marker,names)).toBeUndefined();
});
