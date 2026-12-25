import {afterEach,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {meshCollectV1,meshPolicyV1} from "../🟨️.mjs";

const scratch:string[]=[],DAY=86_400_000,GIB=2**30;
afterEach(()=>{for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});});

function machine(marker:((sha256:string)=>unknown)|undefined){
 const home=mkdtempSync(join(tmpdir(),"held-evidence-"));scratch.push(home);
 const entry=join(home,"entry"),worktree=join(home,"wt"),mesh=join(home,"mesh"),folder=join(worktree,".cache","f"),environment={...process.env,HOME:home,SEMIO_FLEET_ENTRY_DIR:entry,SEMIO_FLEET_MESH_DIR:mesh,XDG_DATA_HOME:join(home,"nowhere")};
 for(const path of [entry,mesh,folder])mkdirSync(path,{recursive:true});writeFileSync(join(entry,"entry.json"),JSON.stringify({version:1,worktree,bootVersion:30}));
 const evidence=join(folder,meshPolicyV1.disk.heldEvidence.file),working=join(folder,"held-stale.jsonl"),text='{"path":"a"}\n'.repeat(4000);writeFileSync(evidence,text);writeFileSync(working,text);
 const sha256=createHash("sha256").update(text).digest("hex");
 if(marker!==undefined)writeFileSync(join(folder,meshPolicyV1.disk.heldEvidence.marker),JSON.stringify(marker(sha256)));
 const collect=()=>meshCollectV1(mesh,"macos",environment,24*GIB,Date.now(),{free:()=>100*GIB,mounted:()=>false,open:()=>[],emergency:{open:()=>null},detach:()=>true});
 return {evidence,working,mesh,sha256,collect};
}

const ago=(days:number)=>new Date(Date.now()-days*DAY).toISOString();

test("evaluated held evidence goes seven days after the marker that names its digest, even with plenty of free space; the working file stays",()=>{
 const host=machine(sha256=>({version:1,sha256,date:ago(8)}));
 if(process.platform!=="win32"&&existsSync("/usr/bin/shasum"))expect(spawnSync("/usr/bin/shasum",["-a","256",host.evidence],{encoding:"utf8"}).stdout.split(" ")[0]).toBe(host.sha256);
 host.collect();
 expect([existsSync(host.evidence),existsSync(host.working)]).toEqual([false,true]);
 const lines=readFileSync(join(host.mesh,"collect.jsonl"),"utf8").trim().split("\n").map(line=>JSON.parse(line));
 expect(lines.filter(row=>row.name==="held-evidence").map(row=>row.state)).toEqual(["removed"]);
});

test("held evidence stays without a marker, with a young one, with another digest or with one that cannot be read",()=>{
 const cases=[undefined,(sha256:string)=>({version:1,sha256,date:ago(6)}),()=>({version:1,sha256:"0".repeat(64),date:ago(30)}),(sha256:string)=>({version:1,sha256}),(sha256:string)=>({version:2,sha256,date:ago(30)}),()=>"done"];
 for(const marker of cases){const host=machine(marker);host.collect();expect(existsSync(host.evidence)).toBe(true);}
});
