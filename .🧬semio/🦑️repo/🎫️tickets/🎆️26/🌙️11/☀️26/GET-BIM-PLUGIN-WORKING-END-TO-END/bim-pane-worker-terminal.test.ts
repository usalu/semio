import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
const dir = new URL("./🗑️generated/bim-pane-worker-terminal-stage/", import.meta.url);
const load = async () => {
  const review = JSON.parse(readFileSync(new URL("review.json",dir),"utf8"));
  const row = review.changes[0], source = readFileSync(new URL(row.after,dir),"utf8");
  expect(Bun.SHA256.hash(source,"hex")).toBe(row.after);
  return import("data:text/javascript;base64," + Buffer.from(new Bun.Transpiler({loader:"ts"}).transformSync(source)).toString("base64"));
};
const fact = () => ({lifetime:{activationGeneration:1n,instanceId:3,guestLifetime:7n},transitionSequence:1n,paneEpoch:1n,windowId:"w",windowKindId:"outline",kind:"committed-mount" as const});
const deferred = () => { let resolve!: (v:any)=>void; const promise = new Promise<any>(r=>resolve=r); return {promise,resolve}; };
test("exact terminal and matching publication drain precede completion; duplicates coalesce", async () => {
  const { PaneLifecycleSettlement } = await load();
  const child = {}, task = deferred(), drain = deferred(), draining = deferred();
  let requests = 0, drains = 0, live = true;
  const adapter = new PaneLifecycleSettlement(child, () => live, async (owner:any,input:any) => { expect(owner).toBe(child); requests++; return task.promise; }, async (owner:any,input:any) => { expect(owner).toBe(child); drains++; draining.resolve(); await drain.promise; });
  let completed = false;
  const first = adapter.settle(child, fact()).then(()=>{completed=true});
  const duplicate = adapter.settle(child, fact());
  expect(requests).toBe(1);
  task.resolve({input:fact(),outcome:"applied"});
  await draining.promise;
  expect(drains).toBe(1);
  expect(completed).toBe(false);
  drain.resolve();
  await Promise.all([first,duplicate]);
  expect(completed).toBe(true);
  await adapter.settle(child,fact());
  expect(requests).toBe(1);
  live = false;
  await expect(adapter.settle(child,fact())).rejects.toThrow();
});
test("foreign, stale, pending and nonterminal outcomes never drain; failures can retry", async () => {
  const { PaneLifecycleSettlement } = await load();
  const child = {}, input = fact(); let result:any = {input:{...input,paneEpoch:2n},outcome:"applied"}, drains=0;
  const adapter = new PaneLifecycleSettlement(child, () => true, async () => result, async () => {drains++});
  await expect(adapter.settle({},input)).rejects.toThrow();
  await expect(adapter.settle(child,input)).rejects.toThrow();
  result = {input,outcome:"fence-applied"};
  await expect(adapter.settle(child,input)).rejects.toThrow();
  result = {input,outcome:"pending"};
  await expect(adapter.settle(child,input)).rejects.toThrow();
  expect(drains).toBe(0);
  result = {input,outcome:"applied"};
  await adapter.settle(child,input);
  expect(drains).toBe(1);
});
test("rejection is terminal and does not drain; concurrent conflicting tuple fails closed", async () => {
  const { PaneLifecycleSettlement } = await load();
  const child = {}, task=deferred(); let requests=0,drains=0;
  const adapter = new PaneLifecycleSettlement(child, () => true, async () => {requests++;return task.promise}, async () => {drains++});
  const first=adapter.settle(child,fact());
  await expect(adapter.settle(child,{...fact(),paneEpoch:2n})).rejects.toThrow();
  task.resolve({input:fact(),outcome:"rejected"});
  await expect(first).rejects.toThrow();
  await expect(adapter.settle(child,fact())).rejects.toThrow();
  expect(requests).toBe(1); expect(drains).toBe(0);
});
test("cancellation or retired owner cannot complete a pending drain", async () => {
  const { PaneLifecycleSettlement } = await load();
  const child={}, drain=deferred(); let live=true;
  const adapter = new PaneLifecycleSettlement(child, () => live, async (_:any,input:any)=>({input,outcome:"applied"}), async()=>{await drain.promise});
  const pending=adapter.settle(child,fact());
  await Promise.resolve(); await Promise.resolve();
  live=false; drain.resolve();
  await expect(pending).rejects.toThrow();
});

test("drain retries retain the exact terminal and lifecycle order is bounded", async () => {
  const { PaneLifecycleSettlement } = await load();
  const child = {}; let calls=0, drains=0;
  const adapter = new PaneLifecycleSettlement(child, () => true, async (_:any,input:any)=>{calls++;return {input,outcome:"applied"}}, async()=>{if (++drains === 1) throw Error("not yet drained")}, 1);
  await expect(adapter.settle(child,fact())).rejects.toThrow();
  await adapter.settle(child,fact());
  expect(calls).toBe(1); expect(drains).toBe(2);
  await expect(adapter.settle(child,{...fact(),windowId:"other"})).rejects.toThrow();
  await expect(adapter.settle(child,{...fact(),transitionSequence:3n,kind:"retired"})).rejects.toThrow();
  const retired = {...fact(),transitionSequence:2n,kind:"retired"};
  await adapter.settle(child,retired);
  await expect(adapter.settle(child,{...retired,transitionSequence:3n,kind:"committed-mount"})).rejects.toThrow();
  await adapter.settle(child,{...retired,transitionSequence:3n,paneEpoch:2n,kind:"committed-mount"});
  expect(calls).toBe(3);
});
test("close cancels unresolved scheduler work without starting a drain", async () => {
  const { PaneLifecycleSettlement } = await load();
  const child={}, run=deferred(); let drains=0;
  const adapter = new PaneLifecycleSettlement(child, () => true, async()=>run.promise, async()=>{drains++});
  const pending=adapter.settle(child,fact());
  adapter.close();
  await expect(pending).rejects.toThrow();
  run.resolve({input:fact(),outcome:"applied"});
  await Promise.resolve();
  expect(drains).toBe(0);
});
test("SQLite independently checks exact lifetime and pane tuple", async () => {
  const { Database } = await import("bun:sqlite");
  const db=new Database(":memory:");
  const exact=db.query("SELECT ? = ? AND ? = ? AND ? = ? AND ? = ? AND ? = ? AND ? = ? AND ? = ? AND ? = ? AS exact");
  const args=["1","3","7","1","1","w","outline","committed-mount"];
  expect(exact.get(...args.flatMap(x=>[x,x]))).toEqual({exact:1});
  const different=args.flatMap(x=>[x,x]); different[9]="2";
  expect(exact.get(...different)).toEqual({exact:0});
  db.close();
});

test("language-independent exact terminal vectors", async () => {
  const { PaneLifecycleSettlement } = await load();
  const vectors=JSON.parse(readFileSync(new URL("./bim-pane-worker-terminal.vectors.json",import.meta.url),"utf8"));
  const convert=(f:any)=>({...f,lifetime:{...f.lifetime,activationGeneration:BigInt(f.lifetime.activationGeneration),guestLifetime:BigInt(f.lifetime.guestLifetime)},transitionSequence:BigInt(f.transitionSequence),paneEpoch:BigInt(f.paneEpoch)});
  for (const v of vectors) {
    const child={}; let drains=0;
    const adapter=new PaneLifecycleSettlement(child,()=>true,async()=>({input:convert(v.returned),outcome:v.outcome}),async()=>{drains++});
    if (v.accepted) await adapter.settle(child,convert(v.input));
    else await expect(adapter.settle(child,convert(v.input))).rejects.toThrow();
    expect(drains).toBe(v.accepted ? 1 : 0);
  }
});
