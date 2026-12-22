import{test,expect}from"bun:test";
import{spawnSync}from"node:child_process";
import{mkdirSync,mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join,resolve}from"node:path";
import{fileURLToPath}from"node:url";
import Ajv from"ajv";
import{requireTestToolV1}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import{UNIT_CACHE_POLICY_V1}from"../../../../🔏️key/🟦️.ts";
import{crateKeyV1,holdLaneV1,readLaneV1,workspaceKeyV1}from"../../../🟦️.ts";
import{acquirePooledLaneV1,holdLanesForWaitingRunV1,planWaitingRunHoldsV1,poolOwnerKeyV1,readPoolV1,type PoolLaneV1}from"../../🟦️.ts";
import corpus from"./🔣️.json";
import corpusSchema from"./🔣️.schema.json";

const base=resolve(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir());mkdirSync(base,{recursive:true});
const scratch=()=>mkdtempSync(join(base,"wr-"));

test("the lanes a waiting run holds are the production rule and the Python oracle verdict of every corpus case",()=>{
 expect(new Ajv({strict:false}).validate(corpusSchema,corpus)).toBe(true);
 const run=spawnSync(requireTestToolV1("python"),["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),fileURLToPath(new URL("./🔣️.json",import.meta.url))],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);
 const verdicts=JSON.parse(run.stdout);
 for(const[index,row]of corpus.entries()){
  expect(planWaitingRunHoldsV1(row.lanes as PoolLaneV1[],row.run),row.id+" production").toEqual(row.expect);
  expect(verdicts[index],row.id+" oracle").toEqual(row.expect);
 }
});

test("a waiting run renews the hold of its own lanes only, so the hold outlives the wait and a lane of another owner is never claimed",async()=>{
 const root=scratch(),mine={session:"s1",agent:"a1"},other={session:"s2",agent:"a1"},quotaBytes=Number.MAX_SAFE_INTEGER,hold=UNIT_CACHE_POLICY_V1.pool.restartHoldMilliseconds;
 try{
  const lane=async(owner:typeof mine,crates:string[])=>{const taken=await acquirePooledLaneV1(root,{crates,workspace:root,owner,quotaBytes});taken.release();return taken.paths.id;};
  const killed=await lane(mine,["hub"]),idle=await lane(mine,["hub","extra"]),foreign=await lane(other,["hub","foreign"]),start=Date.now();
  for(const id of[killed,foreign])expect(holdLaneV1(root,id,start)).toBe(true);
  const first=holdLanesForWaitingRunV1(root,{owner:mine},start+hold-1000);
  expect(first).toEqual([{id:killed,fresh:false}]);
  expect(readLaneV1(root,killed)?.holdUntilMs).toBe(start+2*hold-1000);
  expect(readLaneV1(root,idle)?.holdUntilMs).toBeUndefined();
  expect(readLaneV1(root,foreign)?.holdUntilMs).toBe(start+hold);
  const declared=holdLanesForWaitingRunV1(root,{owner:mine,workspace:root,crates:["hub","extra"]},start+hold);
  expect(declared).toEqual([{id:idle,fresh:true}]);
  expect(readPoolV1(root,start+hold+1).find(row=>row.id===idle)).toMatchObject({held:true,retained:true,owner:poolOwnerKeyV1(mine),workspace:workspaceKeyV1(root),crateKey:crateKeyV1(["hub","extra"])});
  expect(holdLanesForWaitingRunV1(root,{owner:mine,workspace:root,crates:["absent"]},start)).toEqual([]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a waiting run renews only the held lanes of its own source origin, so a lane of a superseded source is never kept alive",async()=>{
 const root=scratch(),mine={session:"s1",agent:"a1"},quotaBytes=Number.MAX_SAFE_INTEGER,hold=UNIT_CACHE_POLICY_V1.pool.restartHoldMilliseconds;
 try{
  const lane=async(origin:string|undefined,crates:string[])=>{const taken=await acquirePooledLaneV1(root,{crates,workspace:root,owner:mine,quotaBytes,...origin===undefined?{}:{origin}});taken.release();return taken.paths.id;};
  const stale=await lane("a".repeat(64),["hub","a"]),current=await lane("b".repeat(64),["hub","b"]),plain=await lane(undefined,["hub","c"]),start=Date.now();
  for(const id of[stale,current,plain])expect(holdLaneV1(root,id,start)).toBe(true);
  expect(holdLanesForWaitingRunV1(root,{owner:mine,origin:"b".repeat(64)},start+hold-1000)).toEqual([{id:current,fresh:false}]);
  expect(readLaneV1(root,stale)?.holdUntilMs).toBe(start+hold);
  expect(readLaneV1(root,current)?.holdUntilMs).toBe(start+2*hold-1000);
  expect(holdLanesForWaitingRunV1(root,{owner:mine},start+hold-1000)).toEqual([{id:plain,fresh:false}]);
  expect(readLaneV1(root,stale)?.holdUntilMs).toBe(start+hold);
 }finally{rmSync(root,{recursive:true,force:true});}
});
