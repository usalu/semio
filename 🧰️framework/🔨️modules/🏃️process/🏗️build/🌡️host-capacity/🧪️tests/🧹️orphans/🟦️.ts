/** 🧹️ Contract: the sidecar files of a grant whose row is gone are removed (`sweepStrayHostGrantFilesV1`, the same rule the shared vector of `🧹️stray-grant-files` fixes) once they are older than the stray grace; the sidecars of a live row and of a grant that is just being published stay. Oracle: an independent Python classification of the same directory. */
import{afterAll,expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{mkdirSync,mkdtempSync,readdirSync,rmSync,utimesSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{sweepStrayHostGrantFilesV1}from"../../🎫️gate/🟦️.ts";
import{readHostCapacityPolicyV1}from"../../📏️decision/🟦️.ts";
import buildPolicy from"../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json"with{type:"json"};

import {requireTestToolV1} from "../../../../🧪️testing/🧰️toolchain/🟦️.ts";
const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const policy=readHostCapacityPolicyV1(buildPolicy.hostCapacity);

test("orphaned grant sidecars are reaped by age, live rows and fresh publications keep theirs, and the result equals a Python classification",()=>{
 const dir=mkdtempSync(join(tmpdir(),"grant-orphans-"));scratch.push(dir);const grants=join(dir,"grants");mkdirSync(grants,{recursive:true});
 const now=Date.now(),old=(name:string)=>{const at=(now-policy.wait.strayGrantMilliseconds!-60_000)/1000;utimesSync(join(grants,name),at,at);};
 for(const name of["LIVEaaaaLIVEaaaa.json","LIVEaaaaLIVEaaaa.format","LIVEaaaaLIVEaaaa.stats","LIVEaaaaLIVEaaaa.upgrade","LIVEaaaaLIVEaaaa.attached","LIVEaaaaLIVEaaaa.wait.5","GONEbbbbGONEbbbb.upgrade","GONEbbbbGONEbbbb.attached","GONEbbbbGONEbbbb.phases","GONEbbbbGONEbbbb.need","GONEbbbbGONEbbbb.wait.7","GONEbbbbGONEbbbb.format","GONEbbbbGONEbbbb.json.9.tmp","FRESHccccFRESHcc.format"])writeFileSync(join(grants,name),"x");
 for(const name of["LIVEaaaaLIVEaaaa.upgrade","LIVEaaaaLIVEaaaa.attached","GONEbbbbGONEbbbb.upgrade","GONEbbbbGONEbbbb.attached","GONEbbbbGONEbbbb.phases","GONEbbbbGONEbbbb.need","GONEbbbbGONEbbbb.wait.7","GONEbbbbGONEbbbb.format","GONEbbbbGONEbbbb.json.9.tmp"])old(name);
 const python=spawnSync(requireTestToolV1("python"),["-I","-c",`import os,sys
d,now,stale=sys.argv[1],int(sys.argv[2]),int(sys.argv[3])
files=sorted(os.listdir(d));rows={f[:-5] for f in files if f.endswith(".json")}
print("\\n".join(f for f in files if not f.endswith(".json") and not f.endswith(".tmp") and "." in f and f.split(".")[0] not in rows and now-os.stat(os.path.join(d,f)).st_mtime*1000>stale))`,grants,String(now),String(policy.wait.strayGrantMilliseconds!)],{encoding:"utf8"});
 expect(python.status,python.stderr).toBe(0);
 const expected=python.stdout.split("\n").filter(Boolean).sort(),removed=[...sweepStrayHostGrantFilesV1(dir,policy.wait.strayGrantMilliseconds!,now)].sort();
 expect(removed).toEqual(expected);
 expect(expected).toEqual(["GONEbbbbGONEbbbb.attached","GONEbbbbGONEbbbb.format","GONEbbbbGONEbbbb.need","GONEbbbbGONEbbbb.phases","GONEbbbbGONEbbbb.upgrade","GONEbbbbGONEbbbb.wait.7"]);
 expect(readdirSync(grants).sort()).toEqual(["FRESHccccFRESHcc.format","GONEbbbbGONEbbbb.json.9.tmp","LIVEaaaaLIVEaaaa.attached","LIVEaaaaLIVEaaaa.format","LIVEaaaaLIVEaaaa.json","LIVEaaaaLIVEaaaa.stats","LIVEaaaaLIVEaaaa.upgrade","LIVEaaaaLIVEaaaa.wait.5"]);
 expect(sweepStrayHostGrantFilesV1(dir,policy.wait.strayGrantMilliseconds!,now)).toEqual([]);
 expect(sweepStrayHostGrantFilesV1(join(dir,"missing"),policy.wait.strayGrantMilliseconds!,now)).toEqual([]);
});
