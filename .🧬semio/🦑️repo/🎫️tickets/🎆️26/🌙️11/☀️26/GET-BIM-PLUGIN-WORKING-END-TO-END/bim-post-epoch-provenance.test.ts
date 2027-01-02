import { expect,test } from "bun:test";
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
const dir=new URL("./🗑️generated/bim-post-epoch-provenance-stage/",import.meta.url);
const load=async()=>{
  const review=JSON.parse(readFileSync(new URL("review.json",dir),"utf8"));
  const text=readFileSync(new URL(review.changes[0].after,dir),"utf8");
  expect(Bun.SHA256.hash(text,"hex")).toBe(review.changes[0].after);
  const root=JSON.parse(readFileSync(new URL("./🗑️generated/bim-candidate-source-1625.json",import.meta.url),"utf8")).root;
  const patch=pathToFileURL(root+"/🧰️framework/🔨️modules/🌐️browser-bundle/🩹️patch-handoff/🟦️.ts").href;
  const receipt=pathToFileURL(root+"/🧰️framework/🔨️modules/🎭️actor/📦️packages/🟦️typescript/🚪️lifetime/🩹️patch/🟦️.ts").href;
  const source=text.replace("@semio-tech/framework/browser-bundle/patch-handoff",patch).replace("../../../../../../../🔨️modules/🎭️actor/📦️packages/🟦️typescript/🚪️lifetime/🩹️patch/🟦️.ts",receipt);
  return import("data:text/javascript;base64,"+Buffer.from(new Bun.Transpiler({loader:"ts"}).transformSync(source)).toString("base64"));
};
const mount={session:"session",sequence:1,type:"mount",windowId:"w",kind:"outline",incarnation:"one"} as const;
const binding={scope:{spaceId:"s",documentId:"d"},clientInstanceId:"c",verifiedSurfaceId:"v",activationGeneration:"1",instanceId:3,lifetime:{activationGeneration:1n,instanceId:3,guestLifetime:7n},mount,paneEpoch:1n};
const offer=(seq:number,revision:number,surface="w")=>({kind:"browser-actor-ui-patch",scope:binding.scope,verifiedSurfaceId:"v",activationGeneration:"1",instanceId:3,receipt:[1,3,7,seq],patches:[{surface,baseRevision:0,revision,ops:[]}]});
const result=(o:any,outcome="acknowledged")=>({clientInstanceId:"c",kind:"browser-actor-ui-patch-result",scope:o.scope,verifiedSurfaceId:o.verifiedSurfaceId,activationGeneration:o.activationGeneration,instanceId:o.instanceId,receipt:o.receipt,verdicts:o.patches.map((p:any)=>outcome==="acknowledged"?{surface:p.surface,revision:p.revision,outcome}:{surface:p.surface,revision:0,outcome,reason:"refused"})});
const fresh=(o:any)=>({kind:"fresh",lifetime:binding.lifetime,mount,paneEpoch:1n,surface:"w",receipt:o.receipt,revision:o.patches[0].revision});
test("only exact fresh committed scheduler outcome yields retained matching acknowledgement",async()=>{
  const {PostEpochPaintLedger}=await load();let live=true;
  const child={},token={},ledger=new PostEpochPaintLedger(child,()=>live);
  expect(ledger.begin(child,token,binding)).toBe(true);
  const o=offer(1,7);
  expect(ledger.commit(child,token,fresh(o))).toBeNull();
  expect(ledger.offer(child,token,o)).toBe(true);
  expect(ledger.commit(child,token,fresh(o))).toBeNull();
  expect(ledger.acknowledge(child,token,{...result(o),receipt:[1,3,7,2]})).toBe(false);
  expect(ledger.acknowledge(child,token,result(o))).toBe(true);
  expect(ledger.commit(child,token,{...fresh(o),paneEpoch:2n})).toBeNull();
  const expected={scope:binding.scope,clientInstanceId:"c",verifiedSurfaceId:"v",activationGeneration:"1",instanceId:3,receipt:o.receipt,mount,surface:"w",revision:7};
  expect(ledger.commit(child,token,fresh(o))).toEqual(expected);
  expect(ledger.commit(child,token,fresh(o))).toEqual(expected);
  expect(ledger.offer(child,token,offer(2,8))).toBe(false);
  live=false;
  expect(ledger.commit(child,token,fresh(o))).toBeNull();
});
test("superseding rejection invalidates old paint and foreign pre-epoch data cannot mint",async()=>{
  const {PostEpochPaintLedger}=await load();const child={},token={},ledger=new PostEpochPaintLedger(child,()=>true);
  expect(ledger.begin(child,token,binding)).toBe(true);
  const a=offer(1,7),b=offer(2,8);
  expect(ledger.offer({},token,a)).toBe(false);
  expect(ledger.offer(child,{},a)).toBe(false);
  expect(ledger.offer(child,token,{...a,receipt:[1,3,8,1]})).toBe(false);
  expect(ledger.offer(child,token,a)).toBe(true);
  expect(ledger.acknowledge(child,token,result(a))).toBe(true);
  expect(ledger.offer(child,token,b)).toBe(true);
  expect(ledger.commit(child,token,fresh(a))).toBeNull();
  expect(ledger.acknowledge(child,token,result(b,"rejected"))).toBe(false);
  expect(ledger.commit(child,token,fresh(b))).toBeNull();
  const c=offer(3,9);
  expect(ledger.offer(child,token,c)).toBe(true);
  expect(ledger.acknowledge(child,token,result(c))).toBe(true);
  expect(ledger.commit(child,token,fresh(c))?.revision).toBe(9);
});
test("same-ID remount and non-target offers never authorize obsolete capture",async()=>{
  const {PostEpochPaintLedger}=await load();const child={},token={};let current=true;
  const ledger=new PostEpochPaintLedger(child,()=>current,1);
  expect(ledger.begin(child,token,binding)).toBe(true);
  expect(ledger.begin(child,{},binding)).toBe(false);
  const a=offer(1,7),unrelated=offer(2,1,"other");
  expect(ledger.offer(child,token,a)).toBe(true);
  expect(ledger.acknowledge(child,token,result(a))).toBe(true);
  expect(ledger.offer(child,token,unrelated)).toBe(false);
  current=false;
  expect(ledger.commit(child,token,fresh(a))).toBeNull();
  ledger.retire(child,mount);
  current=true;
  expect(ledger.commit(child,token,fresh(a))).toBeNull();
  const next={...mount,sequence:3,incarnation:"two"};
  expect(ledger.begin(child,{}, {...binding,mount:next,paneEpoch:2n})).toBe(true);
});

test("conflicting duplicate verdicts and stale offers cannot restore superseded authority",async()=>{
  const {PostEpochPaintLedger}=await load();const child={},token={},ledger=new PostEpochPaintLedger(child,()=>true);
  expect(ledger.begin(child,token,binding)).toBe(true);
  const a=offer(1,7),b=offer(2,8);
  expect(ledger.offer(child,token,a)).toBe(true);
  expect(ledger.acknowledge(child,token,result(a))).toBe(true);
  expect(ledger.acknowledge(child,token,result(a))).toBe(true);
  expect(ledger.acknowledge(child,token,result(a,"rejected"))).toBe(false);
  expect(ledger.commit(child,token,fresh(a))).toBeNull();
  expect(ledger.offer(child,token,b)).toBe(true);
  expect(ledger.offer(child,token,a)).toBe(false);
  expect(ledger.acknowledge(child,token,result(a))).toBe(false);
  expect(ledger.acknowledge(child,token,result(b))).toBe(true);
  expect(ledger.commit(child,token,fresh(b))?.revision).toBe(8);
});
test("language-independent exact provenance vectors",async()=>{
  const {PostEpochPaintLedger}=await load();
  const vectors=JSON.parse(readFileSync(new URL("./bim-post-epoch-provenance.vectors.json",import.meta.url),"utf8"));
  for(const v of vectors){
    const child={},token={},ledger=new PostEpochPaintLedger(child,()=>true),o=offer(1,7);
    expect(ledger.begin(child,token,binding)).toBe(true);
    expect(ledger.offer(child,token,o)).toBe(true);
    expect(ledger.acknowledge(child,token,result(o))).toBe(true);
    const outcome={...fresh(o),kind:v.outcome,receipt:v.receipt,revision:v.revision,paneEpoch:BigInt(v.epoch)};
    expect(ledger.commit(child,token,outcome)!==null).toBe(v.accepted);
  }
});
test("SQLite independently compares receipt, revision, mount and epoch",async()=>{
  const {Database}=await import("bun:sqlite");
  const db=new Database(":memory:");
  const row=db.query("SELECT ? = ? AND ? = ? AND ? = ? AND ? = ? AS exact");
  expect(row.get("[1,3,7,1]","[1,3,7,1]",7,7,"one","one","1","1")).toEqual({exact:1});
  expect(row.get("[1,3,7,1]","[1,3,7,2]",7,7,"one","one","1","1")).toEqual({exact:0});
  expect(row.get("[1,3,7,1]","[1,3,7,1]",7,7,"one","two","1","1")).toEqual({exact:0});
  db.close();
});

test("client wrapper is authenticated and exact-token discard frees only that refresh",async()=>{
  const {PostEpochPaintLedger}=await load();const child={},a={},b={},ledger=new PostEpochPaintLedger(child,()=>true,2);
  expect(ledger.begin(child,a,binding)).toBe(true);
  expect(ledger.begin(child,b,binding)).toBe(false);
  const o=offer(1,7);
  expect(ledger.offer(child,a,o)).toBe(true);
  expect(ledger.acknowledge(child,a,{...result(o),clientInstanceId:"foreign"})).toBe(false);
  expect(ledger.commit(child,a,fresh(o))).toBeNull();
  expect(ledger.acknowledge(child,a,result(o))).toBe(true);
  ledger.discard({},a);
  expect(ledger.commit(child,a,fresh(o))?.revision).toBe(7);
  ledger.discard(child,a);
  expect(ledger.commit(child,a,fresh(o))).toBeNull();
  expect(ledger.begin(child,b,binding)).toBe(true);
  expect(ledger.offer(child,b,o)).toBe(true);
});
