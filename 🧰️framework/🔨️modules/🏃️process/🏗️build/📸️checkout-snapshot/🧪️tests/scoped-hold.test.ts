import {test,expect} from "bun:test";
import {mkdtempSync,mkdirSync,realpathSync,readdirSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {withCheckoutSnapshotV1,withExistingCheckoutSnapshotV1,holdCheckoutSnapshotV1,pruneCheckoutSnapshotsV1,checkoutSnapshotBaseV1,checkoutSnapshotProtocolV1} from "../🟦️.ts";
import fixture from "./scoped-hold.json";
import {createIssuedResourceControlV1,createScriptProcessEnvelope,withContainedIssuedResourceControlV1,withIssuedResourceOperationV1,withScriptProcessEnvelope} from "../../../📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

test("scoped captures hold overlapping attempts and release only their own custody",async()=>{
 const schema={type:"object",required:["schema","contents","expected"],additionalProperties:false,properties:{schema:{const:"semio.checkout-scoped-hold-test/v1"},contents:{type:"string"},expected:{type:"object",required:["during","after"],additionalProperties:false,properties:{during:{const:0},after:{const:1}}}}};
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 const oracle=new Database(":memory:");oracle.run("create table holds (id text primary key)");oracle.run("insert into holds values (?),(?)",["outer","inner"]);const removable=()=>Number((oracle.query("select case when count(*)=0 then 1 else 0 end as n from holds").get() as {n:number}).n);expect(removable()).toBe(fixture.expected.during);oracle.run("delete from holds");expect(removable()).toBe(fixture.expected.after);oracle.close();
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("Ticket output required");const base=realpathSync(mkdtempSync(join(output,"snapshot-hold-"))),live=join(base,"live"),state=join(base,"state");mkdirSync(live);mkdirSync(state);writeFileSync(join(live,"source"),fixture.contents);
 const observation={now:()=>Date.now()+60000,sleep:async()=>{},sleepSync:()=>{},onRetry:()=>{},onSettle:()=>{}},request={workspace:live,state,entries:["source"],observation,retention:{retained:20,minimumFreeBytes:0},environment:{SEMIO_LANGUAGE:"en",SEMIO_LAND_CACHE:join(base,"base")}},prune=()=>pruneCheckoutSnapshotsV1({workspace:live,state,environment:request.environment,retained:0,minimumFreeBytes:0,maximumTotalBytes:0});
 try{
  let first="";
  await expect(withCheckoutSnapshotV1(request,async snapshot=>{first=snapshot.id;expect(await prune()).toHaveLength(fixture.expected.during);await withCheckoutSnapshotV1(request,async other=>{expect(other.id).toBe(first);const holders=join(checkoutSnapshotBaseV1(live,request.environment),checkoutSnapshotProtocolV1().holdersName,first);for(const name of readdirSync(holders))if(name.includes("-"))rmSync(join(holders,name));expect(await prune()).toHaveLength(fixture.expected.during)});expect(await prune()).toHaveLength(fixture.expected.during);throw Error("attempt failed");})).rejects.toThrow("attempt failed");
  expect(await prune()).toEqual([first]);
  let held="";
  await withCheckoutSnapshotV1(request,async snapshot=>{held=snapshot.id;await holdCheckoutSnapshotV1(live,held,request.environment);expect(await prune()).toHaveLength(fixture.expected.during)});
  expect(await prune()).toHaveLength(fixture.expected.during);
 }finally{rmSync(base,{recursive:true,force:true});}
},30000);

test("scoped generation survives until a contained child drains",async()=>{
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("Ticket output required");const base=realpathSync(mkdtempSync(join(output,"snapshot-drain-"))),live=join(base,"live"),state=join(base,"state");mkdirSync(live);mkdirSync(state);writeFileSync(join(live,"source"),fixture.contents);
 const observation={now:()=>Date.now()+60000,sleep:async()=>{},sleepSync:()=>{},onRetry:()=>{},onSettle:()=>{}},request={workspace:live,state,entries:["source"],observation,retention:{retained:20,minimumFreeBytes:0},environment:{SEMIO_LANGUAGE:"en",SEMIO_LAND_CACHE:join(base,"base")}},prune=()=>pruneCheckoutSnapshotsV1({workspace:live,state,environment:request.environment,retained:0,minimumFreeBytes:0,maximumTotalBytes:0});
 let start!:()=>void,finish!:()=>void;const started=new Promise<void>(resolve=>{start=resolve}),pending=new Promise<void>(resolve=>{finish=resolve});let id="";
 try{await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"snapshot-drain",maximumElapsedMilliseconds:10000},{},Date.now()),async invocation=>{const control=createIssuedResourceControlV1(invocation,"snapshot-drain",0);const work=withCheckoutSnapshotV1(request,async snapshot=>{id=snapshot.id;return withContainedIssuedResourceControlV1(control,async child=>{void withIssuedResourceOperationV1(child,async()=>{start();await pending});})});await started;expect(await prune()).toHaveLength(0);finish();expect((await work).status).toBe("completed");expect(await prune()).toEqual([id]);});}finally{finish();rmSync(base,{recursive:true,force:true});}
},30000);

test("existing generation custody is exact, independent and bounded",async()=>{
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("Ticket output required");const base=realpathSync(mkdtempSync(join(output,"snapshot-existing-"))),live=join(base,"live"),foreign=join(base,"foreign");process.env.SEMIO_LAND_CACHE=join(base,"base");mkdirSync(live);mkdirSync(foreign);writeFileSync(join(live,"source"),fixture.contents);
 const observation={now:()=>Date.now()+60000,sleep:async()=>{},sleepSync:()=>{},onRetry:()=>{},onSettle:()=>{}},request={workspace:live,entries:["source"],observation,retention:{retained:20,minimumFreeBytes:0},environment:{SEMIO_LANGUAGE:"en",SEMIO_LAND_CACHE:join(base,"base")}},prune=()=>pruneCheckoutSnapshotsV1({workspace:live,retained:0,minimumFreeBytes:0,maximumTotalBytes:0}),signal=new AbortController().signal;let root="",id="";
 const oracle=new Database(":memory:");oracle.run("create table holds (id text primary key)");oracle.run("insert into holds values (?)",["existing"]);const removable=()=>Number((oracle.query("select count(*)=0 as n from holds").get() as {n:number}).n);
 try{await withCheckoutSnapshotV1(request,async snapshot=>{root=snapshot.root;id=snapshot.id;await expect(withExistingCheckoutSnapshotV1(foreign,root,signal,async()=>{})).rejects.toThrow();await expect(withExistingCheckoutSnapshotV1(live,base,signal,async()=>{})).rejects.toThrow();await withExistingCheckoutSnapshotV1(live,root,signal,async current=>{expect(current.digest).toBe(snapshot.digest);expect(await prune()).toHaveLength(removable());});});await withExistingCheckoutSnapshotV1(live,root,signal,async()=>{await withExistingCheckoutSnapshotV1(live,root,signal,async()=>{expect(await prune()).toHaveLength(removable())});expect(await prune()).toHaveLength(removable())});const alias=join(base,"alias");symlinkSync(root,alias,"dir");await expect(withExistingCheckoutSnapshotV1(live,alias,signal,async()=>{})).rejects.toThrow();const cancelled=new AbortController();cancelled.abort();await expect(withExistingCheckoutSnapshotV1(live,root,cancelled.signal,async()=>{})).rejects.toThrow();await expect(withExistingCheckoutSnapshotV1(live,root,signal,async()=>{throw Error("owned failure")})).rejects.toThrow("owned failure");oracle.run("delete from holds");expect((await prune()).length).toBe(removable());await expect(withExistingCheckoutSnapshotV1(live,root,signal,async()=>{})).rejects.toThrow();}finally{delete process.env.SEMIO_LAND_CACHE;oracle.close();rmSync(base,{recursive:true,force:true});}
},30000);
