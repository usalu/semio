/** 🧹️ Contract: the sidecar files of a grant whose row is gone are removed once they are older than the stale bound; the sidecars of a live row and of a grant that is just being published stay. Oracle: an independent Python classification of the same directory. */
import{afterAll,expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{mkdirSync,mkdtempSync,readdirSync,rmSync,utimesSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{reapOrphanGrantFilesV1}from"../../🎫️gate/📖️status/🟦️.ts";
import{readHostCapacityPolicyV1}from"../../📏️decision/🟦️.ts";
import buildPolicy from"../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json"with{type:"json"};

import {requireTestToolV1} from "../../../../🧪️testing/🧰️toolchain/🟦️.ts";
const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const policy=readHostCapacityPolicyV1(buildPolicy.hostCapacity);

test("orphaned grant sidecars are reaped by age, live rows and fresh publications keep theirs, and the result equals a Python classification",()=>{
 const dir=mkdtempSync(join(tmpdir(),"grant-orphans-"));scratch.push(dir);const grants=join(dir,"grants");mkdirSync(grants,{recursive:true});
 const now=Date.now(),old=(name:string)=>{const at=(now-policy.wait.staleMilliseconds-60_000)/1000;utimesSync(join(grants,name),at,at);};
 for(const name of["live.json","live.format","live.stats","live.upgrade","live.attached","live.wait.5","gone.upgrade","gone.attached","gone.phases","gone.need","gone.wait.7","gone.format","gone.json.9.tmp","fresh.format"])writeFileSync(join(grants,name),"x");
 for(const name of["live.upgrade","live.attached","gone.upgrade","gone.attached","gone.phases","gone.need","gone.wait.7","gone.format","gone.json.9.tmp"])old(name);
 const python=spawnSync(requireTestToolV1("python"),["-I","-c",`import os,sys
d,now,stale=sys.argv[1],int(sys.argv[2]),int(sys.argv[3])
files=sorted(os.listdir(d));rows={f[:-5] for f in files if f.endswith(".json")}
print("\\n".join(f for f in files if not f.endswith(".json") and "." in f and f.split(".")[0] not in rows and now-os.stat(os.path.join(d,f)).st_mtime*1000>stale))`,grants,String(now),String(policy.wait.staleMilliseconds)],{encoding:"utf8"});
 expect(python.status,python.stderr).toBe(0);
 const expected=python.stdout.split("\n").filter(Boolean).sort(),removed=[...reapOrphanGrantFilesV1(dir,now,policy)].sort();
 expect(removed).toEqual(expected);
 expect(expected).toEqual(["gone.attached","gone.format","gone.json.9.tmp","gone.need","gone.phases","gone.upgrade","gone.wait.7"]);
 expect(readdirSync(grants).sort()).toEqual(["fresh.format","live.attached","live.format","live.json","live.stats","live.upgrade","live.wait.5"]);
 expect(reapOrphanGrantFilesV1(dir,now,policy)).toEqual([]);
 expect(reapOrphanGrantFilesV1(join(dir,"missing"),now,policy)).toEqual([]);
});
