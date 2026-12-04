import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { launchEnvironment, ownedListener, ownedReactLease, watchReactProbe, mountedOptions, holdMountedServer } from "./🔍️mounted-launch-policy.mjs";
import fixture from "./🔍️wgpu-launch-cases.json" with {type:"json"};

test("React probe is terminated when launch or lease disappears",async()=>{
 let finish;const stopped=[],child={exited:new Promise(resolve=>{finish=resolve;})},stop=async()=>{stopped.push(true);finish(1);};
 await expect(watchReactProbe(child,()=>{throw Error("lease lost");},stop,5)).rejects.toThrow("lease lost");expect(stopped).toEqual([true]);
 let checked=0;expect(await watchReactProbe({exited:Promise.resolve(0)},()=>{checked++;},async()=>{},5)).toBe(0);expect(checked).toBe(1);
 const cancel=new AbortController();cancel.abort();await expect(watchReactProbe({exited:Promise.resolve(0)},()=>{},async()=>{},5,cancel.signal)).rejects.toThrow("cancelled");
});

test("acceptance options keep the default and reject unsafe combinations", () => {
  expect(mountedOptions([])).toEqual({seconds:10800,wgpuOnly:false,keepServing:false});
  expect(mountedOptions(["--wgpu-only","42","--keep-serving"])).toEqual({seconds:42,wgpuOnly:true,keepServing:true});
  for(const args of [["--keep-serving"],["--wgpu-only","--wgpu-only"],["0"],["21601"],["1","2"],["--unknown"]]) expect(()=>mountedOptions(args)).toThrow();
});

test("retained server ends on cancellation and refuses server failure", async () => {
  await holdMountedServer(Promise.resolve(),{failure:()=>undefined,gone:new Promise(()=>{})});
  await expect(holdMountedServer(new Promise(()=>{}),{failure:()=>undefined,gone:Promise.resolve("exited")})).rejects.toThrow("exited");
  await expect(holdMountedServer(new Promise(()=>{}),{failure:()=>"already exited",gone:new Promise(()=>{})})).rejects.toThrow("already exited");
});

test("fresh recorded launch owns the discovered listener", () => {
  const db = new Database(":memory:");
  db.run("create table process(pid integer, parent integer)");
  for (const row of fixture.processes) db.run("insert into process values (?,?)",row);
  const descendants = new Set(db.query("with recursive tree(pid) as (select ?1 union all select process.pid from process join tree on process.parent=tree.pid) select pid from tree").all(fixture.root.pid).map(row=>row.pid));
  for (const row of fixture.cases) {
    const chain = descendants.has(row.pid) ? [{pid:row.pid},{pid:fixture.root.pid}] : [{pid:row.pid}];
    const current = row.currentStart === null ? undefined : {pid:fixture.root.pid,startMs:row.currentStart};
    const run = () => ownedListener([row.pid],chain,fixture.root,current,{pid:row.pid,startMs:row.listenerStart},fixture.after);
    const react = () => ownedReactLease(fixture.root,current,{lease:{pid:row.pid},process:{pid:row.pid,startMs:row.listenerStart}},chain,fixture.after);
    expect(row.expected).toBe(descendants.has(row.pid) && row.currentStart === fixture.root.startMs);
    if(row.expected) {expect(run()).toBe(row.pid);expect(react().lease.pid).toBe(row.pid);} else {expect(run).toThrow();expect(react).toThrow();}
  }
  expect(()=>ownedReactLease(fixture.root,fixture.root,{lease:{pid:11},process:{pid:12,startMs:1100}},[{pid:12},{pid:10}],fixture.after)).toThrow();
  expect(()=>ownedReactLease({...fixture.root,startMs:1},{...fixture.root,startMs:1},{lease:{pid:12},process:{pid:12,startMs:1100}},[{pid:12},{pid:10}],5000)).toThrow();
  db.close();
});

test("listener ancestry agrees with SQLite recursive ownership oracle", () => {
  const db = new Database(":memory:");
  db.run("create table process(pid integer, parent integer)");
  for (const [pid,parent] of [[10,1],[11,10],[12,11],[20,1]]) db.run("insert into process values (?,?)",[pid,parent]);
  const oracle = db.query("with recursive tree(pid) as (select 10 union all select process.pid from process join tree on process.parent=tree.pid) select pid from tree").all().map(row => row.pid);
  for (const pid of [10,11,12,20]) {
    const chain = pid === 12 ? [{pid:12},{pid:11},{pid:10}] : pid === 11 ? [{pid:11},{pid:10}] : [{pid}];
    const args = [[pid],chain,{pid:10,startMs:1000},{pid:10,startMs:1000},{pid,startMs:1100},1000];
    if (oracle.includes(pid)) expect(ownedListener(...args)).toBe(pid);
    else expect(() => ownedListener(...args)).toThrow();
  }
  expect(() => ownedListener([11,12],[{pid:10}],{pid:10,startMs:1000},{pid:10,startMs:1000},{pid:11,startMs:1100},1000)).toThrow();
  expect(() => ownedListener([11],[{pid:10}],{pid:10,startMs:1000},{pid:10,startMs:2000},{pid:11,startMs:1100},1000)).toThrow();
  expect(() => ownedListener([11],[{pid:10}],{pid:10,startMs:3000},{pid:10,startMs:3000},{pid:11,startMs:1000},3000)).toThrow();
  db.close();
});

test("environment discards diagnostic selectors but retains managed admission", () => {
  expect(launchEnvironment({SEMIO_PROBE_URL:"override",SEMIO_PLUGIN_CATALOG:"override",SEMIO_DEV_SERVE_INSTANCE_ROOT:"override",SEMIO_PLAYGROUND_SESSION_OUTPUT_ROOT:"override",SEMIO_RUNTIME_DIAGNOSTICS:"1",SEMIO_WORKSPACE_ROOT_PATH:"override",SEMIO_WGPU_COMPOSITION_PATH:"override",S_OS_PORT:"42",S_DATA_DIR:"override",S_HUB_URL:"override",S_LOCAL_ONLY:"0",SEMIO_AGENT_SESSION:"address",PATH:"path"})).toEqual({SEMIO_AGENT_SESSION:"address",PATH:"path"});
});
