/** 🧮️ A guarded inode receipt is reused only for the same launch and volume. */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import Ajv from"ajv";
import schema from"../../🧬️schema/🔣️.json" with {type:"json"};
import fixture from"./📋️cases.json" with {type:"json"};
import{readyInodeGuardNeedV1,READY_POLICY_V1 as P,type ReadyTimingV1}from"../../🟦️.ts";
import{CAS_RESERVE_FACTOR_V1 as factor}from"../../../../../🗄️cas/🧬️schema/🟦️.ts";

test("persisted guard cases agree with an independent Python model",()=>{
 const run=spawnSync("python3",["-I","-c",`import json,sys,math
f=json.loads(sys.argv[1]); factor=float(sys.argv[2]); floor=int(sys.argv[3]); percent=int(sys.argv[4]);out=[]
for c in f['cases']:
 k=c['change']; b=f['baseline']; total=k.get('total',b['total']); valid=c['expected'] not in ('none',)
 free=total-1 if k.get('ceiling') else b['free']; drain=free-f['free']+f['floor']
 out.append(min(max(floor,total*percent//100),math.ceil(drain*factor)) if valid else 0)
print(json.dumps(out))`,JSON.stringify(fixture),String(factor),String(P.diskDefaultRequirement.inodes),String(P.diskGrowth.ceilingPercent)],{encoding:"utf8"});
 expect(run.status).toBe(0);
 const actual=fixture.cases.map(({change})=>{
  const c=change as Record<string,unknown>,total=c.total===undefined?fixture.baseline.total:c.total as number|null,baseline={...fixture.baseline,free:c.ceiling?fixture.baseline.total-1:fixture.baseline.free};
  const guard={baseline,free:fixture.free,floor:fixture.floor},row={stage:fixture.baseline.stage,outcome:"interrupted",...c.guard===false?{}:{inodeGuard:JSON.parse(JSON.stringify(guard))}} as ReadyTimingV1;
  const runs=c.success?[row,{...row,outcome:"ok" as const,inodeGuard:undefined}]:[row];
  return readyInodeGuardNeedV1(String(c.stage??"tools"),runs,total,{...fixture.identity,...c.origin?{origin:String(c.origin)}:{},...c.device?{device:String(c.device)}:{},...c.digest?{digest:String(c.digest)}:{}});
 });
 expect(actual).toEqual(JSON.parse(run.stdout));
});

test("the inode witness satisfies the independent JSON Schema validator",()=>{
 const validate=new Ajv({strict:false}).compile({$ref:"#/definitions/InodeGuard",definitions:schema.definitions});
 expect(validate({baseline:fixture.baseline,free:fixture.free,floor:fixture.floor})).toBe(true);
 expect(validate({baseline:{...fixture.baseline,device:"unknown"},free:fixture.free,floor:fixture.floor})).toBe(false);
});
