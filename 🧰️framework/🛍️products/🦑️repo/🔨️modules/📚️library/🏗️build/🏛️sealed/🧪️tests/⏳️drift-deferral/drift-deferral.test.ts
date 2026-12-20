/** ⏳️ Contract: continuous edits cannot keep a worker on an old snapshot for ever. A drifted, unblocked tree promotes once the drift was first seen `deferMaximumMilliseconds` ago (`stage.deferMaximumMilliseconds` for a readiness stage) although the newest change is never quiet; before that bound, and for a blocked tree, nothing changes. The vectors are language-agnostic JSON; an independent Python oracle regenerates them; the check record keeps `driftedSinceMs`.
 * @see ../../🟦️.ts `sealedExplicitActionV1`, ./oracle.py */
import{spawnSync}from"node:child_process";
import{writeFileSync,mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{fileURLToPath}from"node:url";
import Ajv from"ajv";
import{expect,test}from"bun:test";
import{sealedCheckedOfV1,sealedExplicitActionV1,sealedPolicyV1}from"../../🟦️.ts";
import schema from"../../🧬️schema/🔣️.json"with{type:"json"};
import vectors from"./vectors.json"with{type:"json"};

const promotion=sealedPolicyV1.promotion;
type World=Readonly<{now:number;age:number;since:number|null;recorded:boolean;stage:boolean;blocked:boolean;drifted:boolean;quiet:number;driftedFor:number|null;restarted:boolean;current:boolean}>;
const run=(w:World)=>sealedExplicitActionV1({now:w.now,promotedAtMs:w.now-w.age,checked:w.since===null?undefined:{atMs:w.now-w.since,drifted:w.recorded,...w.driftedFor===null?{}:{driftedSinceMs:w.now-w.driftedFor}},restarted:w.restarted,drifted:()=>w.drifted,changedAtMs:()=>w.now-w.quiet,blocked:()=>w.blocked,current:w.current,stage:w.stage});

test("the vectors carry the rules of the sealed policy and the policy matches the schema",()=>{
 expect(vectors.rules).toEqual({aged:promotion.agedMilliseconds,settle:promotion.settleMilliseconds,notice:promotion.noticeMilliseconds,defer:promotion.deferMaximumMilliseconds,stageSettle:promotion.stage.settleMilliseconds,stageDefer:promotion.stage.deferMaximumMilliseconds,reuse:promotion.stage.reuseMilliseconds});
 const ajv=new Ajv({strict:false}),check=ajv.compile({...schema.properties.promotion,definitions:undefined});
 expect(check(promotion),JSON.stringify(check.errors)).toBe(true);
 expect(promotion.stage.deferMaximumMilliseconds).toBeLessThan(promotion.deferMaximumMilliseconds);
 expect(promotion.deferMaximumMilliseconds).toBeLessThan(promotion.agedMilliseconds);
});

test("the verdict of every world equals the stored verdict of the independent oracle",()=>{
 const seen=new Set<string>();
 for(const row of vectors.worlds){
  const got=run(row.world as World);
  expect({action:got.action,probed:got.probed,drifted:got.drifted,notice:got.notice},JSON.stringify(row.world)).toEqual(row.expect as never);
  seen.add(got.action);
 }
 expect([...seen].sort()).toEqual(["promote","run"]);
});

test("the Python oracle regenerates the stored vectors",()=>{
 const directory=mkdtempSync(join(tmpdir(),"drift-deferral-"));
 try{
  const seed=join(directory,"seed.json");writeFileSync(seed,JSON.stringify({rules:vectors.rules,worlds:vectors.worlds.map(row=>({world:row.world}))}));
  const done=spawnSync("python3",["-I",fileURLToPath(new URL("./oracle.py",import.meta.url)),seed],{encoding:"utf8"});
  expect(done.status,done.stderr).toBe(0);
  expect(JSON.parse(done.stdout)).toEqual(JSON.parse(JSON.stringify(vectors)));
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("a continuously edited tree promotes after the bound and not a moment before, for a stage and an ordinary command",()=>{
 const base={now:1e13,age:promotion.stage.reuseMilliseconds+1,since:promotion.noticeMilliseconds,recorded:true,blocked:false,drifted:true,quiet:0,restarted:false,current:false} as const;
 for(const stage of[true,false]){
  const bound=stage?promotion.stage.deferMaximumMilliseconds:promotion.deferMaximumMilliseconds;
  expect(run({...base,stage,driftedFor:bound-1}).action).toBe("run");
  expect(run({...base,stage,driftedFor:bound}).action).toBe("promote");
  expect(run({...base,stage,driftedFor:bound,blocked:true}).action).toBe("run");
 }
});

test("the check record keeps the first sighting of a drift and refuses unknown keys",()=>{
 const record={version:1,entry:"e",digest:"a".repeat(64),atMs:5,drifted:true,refreshedAtMs:null,driftedSinceMs:3};
 expect(sealedCheckedOfV1(record)).toEqual(record as never);
 expect(sealedCheckedOfV1({...record,driftedSinceMs:undefined,extra:1})).toBeUndefined();
 expect(sealedCheckedOfV1({version:1,entry:"e",digest:"a".repeat(64),atMs:5,drifted:false,refreshedAtMs:null})).toBeDefined();
});
