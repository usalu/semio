import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdir,mkdtemp,readdir,rm,writeFile} from "node:fs/promises";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {checkoutSnapshotBaseV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {collectCheckoutStagesV1} from "../⌨️command/📸️checkout-stages/🟦️.ts";
import cases from "./checkout-stage-pressure.json" with {type:"json"};

test.each(cases)("$name",async fixture=>{
 const scratch=await mkdtemp(join(process.env.SEMIO_CHECKOUT_TEST_SCRATCH??tmpdir(),"sp-"));
 const db=new Database(":memory:");
 try{
  const owner=Bun.spawn(["repo","tools","exec","--light","bun","--","--version"],{stdout:"ignore",stderr:"ignore"});
  expect(await owner.exited).toBe(0);
  const workspace=join(scratch,"w"),backing=join(scratch,"p"),environment={SEMIO_LAND_CACHE:scratch};
  const base=checkoutSnapshotBaseV1(workspace,environment);
  expect(base.startsWith(scratch)).toBe(true);
  await mkdir(backing);await mkdir(base,{recursive:true});
  const names={dead:".t"+owner.pid+"-01234567",live:".t"+process.pid+"-01234567",malformed:".t"+owner.pid+"-unknown",complete:"a".repeat(12)};
  for(const name of Object.values(names)){
   await mkdir(join(base,name));await writeFile(join(base,name,"bytes"),"owned fixture");
  }
  const device=(path:string)=>path===base?fixture.stageDevice:path===backing?fixture.pressureDevice:undefined;
  const stop=new AbortController(),reason=Error("cancel reclaim");
  const pending=collectCheckoutStagesV1(workspace,{...environment,...fixture.issued?{SEMIO_DISK_RECOVERY_CHILD:"1",SEMIO_CHECKOUT_RECLAIM_BACKING:backing}:{}},
   {dryRun:fixture.dryRun,only:new Set([fixture.area])},{device,signal:stop.signal,progress:()=>{if(fixture.cancel)stop.abort(reason);}});
  if(fixture.cancel)await expect(pending).rejects.toBe(reason);
  else expect(await pending).toEqual(fixture.remaining.dead?[]:[names.dead]);
  const remaining=await readdir(base);
  const result=Object.fromEntries(Object.entries(names).map(([role,name])=>[role,remaining.includes(name)]));
  const independent=db.query(`select json_group_object(key,case when key='dead' and (?=? or ?) and ? and not ? and not ? and ?='source-snapshots' then json('false') else json('true') end) as result
   from json_each(?)`).get(fixture.stageDevice,fixture.pressureDevice,+fixture.hosted,+fixture.issued,+fixture.dryRun,+fixture.cancel,fixture.area,JSON.stringify(names)) as {result:string};
  expect(result).toEqual(fixture.remaining);
  expect(JSON.parse(independent.result)).toEqual(fixture.remaining);
 }finally{db.close();await rm(scratch,{recursive:true,force:true});}
});
