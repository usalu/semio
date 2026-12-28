/** 🚨️ Contract: the emergency tier of the disk collector acts only below the hard floor, takes only rebuildable repository partitions and trees that no live process holds and no live lease covers, sets a partition aside under its self-heal sibling name, and keeps a mounted volume aside until the next restart; the vectors of the JSON fixture are language-agnostic and the Python oracle plays the same fixture.
 * @see ../🟨️.mjs
 * @see ./🐍️oracle/🐍️.py */
import{afterEach,expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,utimesSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{emergencyCacheVerdictV1,emergencyCollectV1,emergencyClassifyV1,emergencyCriticalFloorV1,emergencyCwdOnlyV1,emergencyHoldersV1,emergencyLeaseLiveV1,emergencyLeaseNameV1,emergencyParseOpenV1,emergencyPlanV1,emergencyPortsV1,emergencyResourcesV1,emergencySiblingV1}from"../🟨️.mjs";
import type{EmergencyPortsV1,EmergencyRowV1}from"../🟨️.d.mts";
import{meshCollectV1,meshNoticeV1,meshPolicyV1,meshSchemaV1}from"../../🟨️.mjs";
import{compileJsonSchemaSubset}from"../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import vectors from"./🧫️fixtures/🔣️.json"with{type:"json"};

/** 🧊️ No collect of this file reaches a command that deletes, ends or unmounts something on the machine it runs on: these ports stand in for `hdiutil detach`, `umount`, process signals, the process table and `tmutil`. */
const noRealCommands={detach:()=>false,emergency:{signal:()=>false,umount:()=>false,table:()=>null},reclaim:{dates:()=>[],thin:()=>({status:1,error:"no real command in a test"})},outputs:{release:()=>"no real command in a test"}};

const GIB=2**30,here=import.meta.dirname,policy=meshPolicyV1.disk.emergency,scratch:string[]=[];
const validate=(definition:string,value:unknown)=>compileJsonSchemaSubset({$ref:`#/definitions/${definition}`},meshSchemaV1).validate(value).length===0;
const temporary=()=>{const path=mkdtempSync(join(tmpdir(),"emergency-"));scratch.push(path);return path;};
afterEach(()=>{for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});});

test("the plan, holders, leases, lease scan, cache verdict and sibling name play the shared vectors",()=>{
 for(const row of vectors.plans){
  const got=emergencyPlanV1({freeBytes:row.free,floorBytes:row.floorBytes,targetBytes:row.targetBytes,critical:(row as {critical?:boolean}).critical,items:row.items as never});
  expect({active:got.active,items:got.items,projected:got.projectedFreeBytes},row.name).toEqual(row.expect as never);
 }
 for(const row of vectors.holders)expect(emergencyHoldersV1(emergencyParseOpenV1(row.text),row.roots,row.self),row.name).toEqual(row.expect);
 for(const row of vectors.classify.cases)expect(emergencyClassifyV1(vectors.classify.table,row.pid,vectors.classify.critical as never,vectors.classify.workspace,row.self),row.name).toBe(row.expect);
 for(const row of vectors.criticalFloors)expect(emergencyCriticalFloorV1(row,row.volumeBytes),row.name).toBe(row.expect);
 expect(vectors.classify.critical).toEqual(policy.critical);
 for(const row of vectors.cwdOnly)expect(emergencyCwdOnlyV1(emergencyParseOpenV1(row.text),row.roots,row.self),row.name).toEqual(row.expect);
 for(const row of vectors.leases)expect(emergencyLeaseLiveV1(row.dirs,policy.leaseResourcePrefix,row.held,row.queued),row.name).toBe(row.expect);
 for(const row of vectors.resources)expect(emergencyResourcesV1(row.text,row.prefix),row.name).toEqual(row.expect);
 for(const row of vectors.caches)expect(emergencyCacheVerdictV1(row,vectors.cachePolicy),row.name).toBe(row.expect);
 for(const row of vectors.siblings)expect(emergencySiblingV1(row.directory,row.stamp,row.prefix,row.characters)).toBe(row.expect);
 for(const row of vectors.leaseNames)expect(emergencyLeaseNameV1(row.resource)).toBe(row.expect);
 expect(vectors.cachePolicy).toEqual({worktreeCacheAgeMilliseconds:policy.worktreeCacheAgeMilliseconds,worktreeCacheMinimumBytes:policy.worktreeCacheMinimumBytes});
});

test("the python oracle plays the same fixture without a mismatch",()=>{
 const run=spawnSync("python3",["-I",join(here,"🐍️oracle","🐍️.py")],{encoding:"utf8"});
 expect(run.stdout).toBe("");expect(run.status).toBe(0);
});

const file=(path:string,bytes:number,at?:number)=>{mkdirSync(dirname(path),{recursive:true});writeFileSync(path,Buffer.alloc(bytes,1));if(at!==undefined)utimesSync(path,at/1000,at/1000);};
const age=(path:string,at:number)=>{for(const name of readdirSync(path,{withFileTypes:true}))if(name.isDirectory())age(join(path,name.name),at);utimesSync(path,at/1000,at/1000);for(const name of readdirSync(path))utimesSync(join(path,name),at/1000,at/1000);};
const build=()=>{
 const worktree=temporary(),root=join(worktree,".cache","b");
 file(join(root,"p","m","a.bin"),300_000);file(join(root,"p","image.json"),20);
 file(join(root,"n","m","b.bin"),200_000);file(join(root,"o","m","c.bin"),100_000);
 file(join(root,"t","m","tools.bin"),50_000);file(join(root,"l","m","lease.bin"),50_000);
 file(join(worktree,".r","u","unit.bin"),400_000);
 mkdirSync(join(root,"c"),{recursive:true});
 mkdirSync(join(worktree,policy.nativeRoot,...policy.leaseDirectory),{recursive:true});
 return worktree;
};
const fake=(worktree:string,over:Partial<EmergencyPortsV1>&{rows?:{pid:number;command:string;path:string}[];mounts?:{device:string;path:string}[]|null}={}):{ports:EmergencyPortsV1;bytes:()=>number;start:number}=>{
 const real=emergencyPortsV1(policy,()=>0),size=()=>["p","n","o"].reduce((sum,name)=>sum+real.size(join(worktree,".cache","b",name),Date.now()+10_000).bytes,0)+real.size(join(worktree,".r","u"),Date.now()+10_000).bytes+[...readdirSync(join(worktree,".cache","b"))].filter(name=>name.startsWith("birth-")).reduce((sum,name)=>sum+real.size(join(worktree,".cache","b",name),Date.now()+10_000).bytes,0);
 const start=size(),{rows=[],mounts=[],...rest}=over;
 const ports:EmergencyPortsV1={...real,signal:()=>false,umount:()=>false,free:()=>10*GIB-start+(start-size()),open:()=>rows,mounts:()=>mounts,attachments:()=>[],self:[],...rest};
 return{ports,bytes:size,start};
};
const request=(worktree:string,extra:object={})=>({worktree,policy,prefix:meshPolicyV1.disk.retainedBirthPrefix,floorBytes:24*GIB,targetBytes:32*GIB,nowMs:Date.now(),deadline:Date.now()+30_000,...extra});
const siblings=(worktree:string)=>readdirSync(join(worktree,".cache","b")).filter(name=>name.startsWith("birth-"));
const states=(rows:readonly EmergencyRowV1[])=>Object.fromEntries(rows.map(row=>[row.id,row.state]));

test("kernel attached or unknown images never lose their backing",()=>{
 const oracle=spawnSync("python3",["-I","-c",`import json,sys; print(json.dumps([x["attachment"] in ("other","none") for x in json.load(sys.stdin)]))`],{input:JSON.stringify(vectors.attachmentCases),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);const expected=JSON.parse(oracle.stdout) as boolean[];
 for(const [index,sample] of vectors.attachmentCases.entries()){
  const worktree=build(),base=join(worktree,".cache","b","p"),backing=join(base,"fixed.dmg"),mount={device:"/dev/disk25s1",path:join(base,"m")};file(backing,4096);let mounted=sample.mounted;
  const attachments=()=>sample.attachment==="unknown"?null:sample.attachment==="own"?[backing]:sample.attachment==="other"?[join(worktree,"other.dmg")]:[];
  const {ports}=fake(worktree,{mounts:mounted?[mount]:[],attachments,umount:()=>{mounted=false;return true;}});
  const active={...ports,mounts:()=>mounted?[mount]:[]};
  emergencyCollectV1(request(worktree),active);expect(!existsSync(base),sample.name).toBe(sample.removed);expect(sample.removed,sample.name).toBe(expected[index]);
 }
});

test("an attachment appearing after rename keeps the retained backing",()=>{
 const worktree=build(),base=join(worktree,".cache","b","p"),backing=join(base,"fixed.dmg");file(backing,4096);let calls=0;
 const {ports}=fake(worktree,{attachments:()=>++calls===1?[]:[backing]});
 const result=emergencyCollectV1(request(worktree),ports),row=result.rows.find(item=>item.id==="products")!;
 expect(row.state).toBe("kept");const retained=siblings(worktree);expect(retained.length).toBeGreaterThan(0);expect(retained.some(name=>existsSync(join(worktree,".cache","b",name,"fixed.dmg")))).toBe(true);
});

test("idle partitions and the unit cache go, tools, leases and the control directory never",()=>{
 const worktree=build(),{ports}=fake(worktree),seen:EmergencyRowV1[]=[];
 const done=emergencyCollectV1(request(worktree),ports,row=>seen.push(row));
 expect(done.active).toBe(true);expect(seen).toEqual(done.rows);
 expect(states(done.rows)).toEqual({"unit-cache":"removed",products:"removed",nx:"removed",diagnostics:"removed"});
 expect(done.bytes).toBeGreaterThanOrEqual(1_000_000);
 for(const name of ["p","n","o"])expect(existsSync(join(worktree,".cache","b",name))).toBe(false);
 expect(siblings(worktree)).toEqual([]);
 expect(existsSync(join(worktree,".r","u"))).toBe(true);expect(readdirSync(join(worktree,".r","u"))).toEqual([]);
 for(const name of ["t","l","c"])expect(existsSync(join(worktree,".cache","b",name))).toBe(true);
 for(const row of done.rows)expect(meshNoticeV1(row.key,row.params).en).not.toMatch(/\{[a-z]+\}/u);
});

test("above the hard floor, with an unreadable disk, and in a dry run nothing is touched",()=>{
 const worktree=build(),{ports,bytes,start}=fake(worktree);
 expect(emergencyCollectV1(request(worktree,{floorBytes:5*GIB}),ports).active).toBe(false);
 expect(emergencyCollectV1(request(worktree),{...ports,free:()=>null}).active).toBe(false);
 const dry=emergencyCollectV1(request(worktree,{dryRun:true}),ports);
 expect(Object.values(states(dry.rows)).every(state=>state==="would-remove")).toBe(true);expect(bytes()).toBe(start);
});

test("a live holder, a live lease and unreadable facts keep a partition",()=>{
 const worktree=build(),root=join(worktree,".cache","b"),lease=join(worktree,policy.nativeRoot,...policy.leaseDirectory,emergencyLeaseNameV1(policy.leaseResourcePrefix+join(root,"n")));
 writeFileSync(lease,Buffer.concat([Buffer.from("SQLite format 3\0"),Buffer.from(policy.leaseResourcePrefix+join(root,"n")),Buffer.alloc(40)]));
 const {ports}=fake(worktree,{rows:[{pid:4242,command:"node",path:join(root,"p","m","a.bin")},{pid:4243,command:"repo",path:lease}]});
 const done=emergencyCollectV1(request(worktree),ports);
 expect(states(done.rows)).toEqual({"unit-cache":"removed",products:"kept",nx:"kept",diagnostics:"removed"});
 expect(done.rows.find(row=>row.id==="products")!.key).toBe("mesh.emergency-held");
 expect(done.rows.find(row=>row.id==="nx")!.key).toBe("mesh.emergency-leased");
 expect(existsSync(join(root,"p"))).toBe(true);expect(existsSync(join(root,"n"))).toBe(true);
 const blind=build(),unknown=emergencyCollectV1(request(blind),{...fake(blind).ports,open:()=>null});
 expect(Object.values(states(unknown.rows)).every(state=>state==="kept")).toBe(true);
 expect(new Set(unknown.rows.map(row=>row.key))).toEqual(new Set(["mesh.emergency-holders-unknown"]));
 expect(existsSync(join(blind,".cache","b","p"))).toBe(true);
});

test("a dead holder does not hold: only the processes of the listing count, and an image helper holds nothing but its backing file",()=>{
 const worktree=build(),root=join(worktree,".cache","b"),{ports}=fake(worktree,{rows:[{pid:7,command:"node",path:join(root,"pp","other")},{pid:8,command:"diskimages-helper",path:join(root,"p","backing.img")}]});
 expect(states(emergencyCollectV1(request(worktree),ports).rows).products).toBe("removed");
 const busy=build(),kept=emergencyCollectV1(request(busy),fake(busy,{rows:[{pid:9,command:"mds",path:join(busy,".cache","b","p","m","a.bin")}]}).ports).rows.find(row=>row.id==="products")!;
 expect(kept.params.holders).toBe("9 mds /m/a.bin");expect(meshNoticeV1(kept.key,kept.params).de).toContain("9 mds");
});

test("a still mounted volume is set aside under the self-heal sibling name and keeps its bytes until the restart",()=>{
 const worktree=build(),root=join(worktree,".cache","b"),mount={device:"/dev/disk9s1",path:join(root,"p","m")};
 const {ports}=fake(worktree,{mounts:[mount],umount:()=>false});
 const done=emergencyCollectV1(request(worktree),ports),row=done.rows.find(item=>item.id==="products")!;
 expect(row.state).toBe("retained-mounted");expect(row.freedBytes).toBe(0);expect(row.key).toBe("mesh.emergency-retained-mounted");
 expect(existsSync(join(root,"p"))).toBe(false);
 const aside=siblings(worktree);expect(aside).toHaveLength(1);expect(aside[0]).toMatch(/^birth-[0-9a-f]{24}$/u);
 expect(existsSync(join(root,aside[0],"m","a.bin"))).toBe(true);expect(row.params.sibling).toBe(aside[0]);
 expect(validate("CollectResult",{floorBytes:1,freeBeforeBytes:1,freeAfterBytes:1,freedBytes:0,reached:false,steps:[],remaining:[],blocked:[],images:[],emergency:done.rows.map(item=>({id:item.id,kind:item.kind,bytes:item.bytes,freedBytes:item.freedBytes,state:item.state,notice:meshNoticeV1(item.key,item.params)}))})).toBe(true);
});

test("a mounted volume that unmounts and whose image helper ends is removed at once, a refused unmount keeps it aside",()=>{
 const worktree=build(),root=join(worktree,".cache","b"),mount={device:"/dev/disk9s1",path:join(root,"p","m")},calls:string[]=[];
 file(join(root,"p","backing.img"),2000);
 const tight={...policy,backingMinimumBytes:1000};let unmounted=false,alive=true;
 const {ports}=fake(worktree,{mounts:[mount],umount:device=>{calls.push(`umount ${device}`);unmounted=true;return true;},open:()=>unmounted?[{pid:555,command:"diskimages-helper",path:join(root,"p","backing.img")},{pid:556,command:"someone",path:join(root,"p","backing.img")}]:[],signal:(pid,name)=>{calls.push(`${name} ${pid}`);alive=false;return true;},alive:pid=>pid===555&&alive});
 const done=emergencyCollectV1(request(worktree,{policy:tight}),ports),row=done.rows.find(item=>item.id==="products")!;
 expect(calls).toEqual(["umount /dev/disk9s1","SIGTERM 555"]);
 expect(row.state).toBe("removed");expect(row.key).toBe("mesh.emergency-released");expect(siblings(worktree)).toEqual([]);expect(existsSync(join(root,"p"))).toBe(false);
 const held=build(),refused=emergencyCollectV1(request(held),fake(held,{mounts:[{device:"/dev/disk9s1",path:join(held,".cache","b","p","m")}],umount:()=>false}).ports);
 expect(states(refused.rows).products).toBe("retained-mounted");expect(siblings(held)).toHaveLength(1);
});

test("a retired sibling that is still mounted is released like a set-aside partition, an idle one is removed",()=>{
 const worktree=build(),root=join(worktree,".cache","b"),prefix=meshPolicyV1.disk.retainedBirthPrefix;
 const mountedStamp="1:10:16877",idleStamp="1:11:16877";
 const aside=join(root,emergencySiblingV1(join(root,"p"),mountedStamp,prefix,policy.identityDigestCharacters));
 const idle=join(root,emergencySiblingV1(join(root,"n"),idleStamp,prefix,policy.identityDigestCharacters)),calls:string[]=[];
 file(join(aside,"m","x.bin"),1000);file(join(aside,"backing.img"),2000);file(join(idle,"m","y.bin"),1000);
 let unmounted=false;
 const stamp=emergencyPortsV1(policy,()=>0).stamp;
 const {ports}=fake(worktree,{stamp:path=>path===aside?mountedStamp:path===idle?idleStamp:stamp(path),mounts:[{device:"/dev/disk5s1",path:join(aside,"m")}],umount:device=>{calls.push(device);unmounted=true;return true;},open:()=>unmounted?[{pid:31,command:"diskimages-helper",path:join(aside,"backing.img")}]:[{pid:31,command:"diskimages-helper",path:join(aside,"backing.img")}],signal:()=>true,alive:()=>false});
 const done=emergencyCollectV1(request(worktree,{policy:{...policy,backingMinimumBytes:1000}}),ports);
 expect(done.rows.filter(row=>row.kind==="retained").map(row=>[row.state,row.key]).sort()).toEqual([["removed","mesh.emergency-released"],["removed","mesh.emergency-removed"]]);
 expect(calls).toEqual(["/dev/disk5s1"]);expect(existsSync(aside)).toBe(false);expect(existsSync(idle)).toBe(false);
});

test("the tier stops between items when the free space is back at the target, on cancel and on time out",()=>{
 const worktree=build(),{ports}=fake(worktree,{free:()=>40*GIB}),idle=emergencyCollectV1(request(worktree),{...ports,free:()=>20*GIB});
 expect(idle.active).toBe(true);
 const stop=build(),cut=emergencyCollectV1(request(stop,{cancelled:()=>true}),fake(stop).ports);
 expect(cut.note).toBe("cancelled");expect(existsSync(join(stop,".cache","b","p"))).toBe(true);
 const late=build(),spent=emergencyCollectV1(request(late,{deadline:Date.now()-1}),fake(late).ports);
 expect(spent.note).toBe("timed out");expect(existsSync(join(late,".cache","b","p"))).toBe(true);
});

test("collect of the fleet gate runs the tier below the hard floor only, and its rows and notices are in the schema",()=>{
 const home=temporary(),entry=join(home,"entry"),directory=join(home,"mesh"),worktree=build(),now=Date.now();
 mkdirSync(directory,{recursive:true});mkdirSync(entry,{recursive:true});writeFileSync(join(entry,"entry.json"),JSON.stringify({version:1,worktree,bootVersion:30}));
 const environment={...process.env,HOME:home,SEMIO_FLEET_ENTRY_DIR:entry,SEMIO_FLEET_MESH_DIR:directory,XDG_DATA_HOME:join(home,"nowhere"),XDG_CACHE_HOME:join(home,".cache"),LOCALAPPDATA:join(home,"AppData","Local")},floor=24*GIB,root=join(worktree,".cache","b");
 const above=meshCollectV1(directory,"macos",environment,floor,now,{...noRealCommands,free:()=>30*GIB});
 expect(above.emergency).toEqual([]);expect(existsSync(join(root,"p"))).toBe(true);
 const between=meshCollectV1(directory,"macos",environment,floor,now,{...noRealCommands,free:()=>floor+GIB});
 expect(between.emergency).toEqual([]);expect(existsSync(join(root,"p"))).toBe(true);
 const below=meshCollectV1(directory,"macos",environment,floor,now,{...noRealCommands,free:()=>existsSync(join(root,"p"))?2*GIB:30*GIB});
 expect(validate("CollectResult",below)).toBe(true);
 expect(below.emergency!.map(row=>row.state)).toContain("removed");expect(existsSync(join(root,"p"))).toBe(false);
 expect(below.steps.map(step=>step.name)).toContain("repository-partitions");
 const lines=readFileSync(join(directory,"collect.jsonl"),"utf8").trim().split("\n").map(line=>JSON.parse(line)).filter(row=>row.name==="repository-partitions"&&row.state==="removed");
 expect(lines.length).toBeGreaterThan(0);expect(lines.every(row=>typeof row.en==="string"&&typeof row.de==="string")).toBe(true);
});

test("the worktree cache below the hard floor gives up big entries that are only 30 minutes old",()=>{
 const home=temporary(),entry=join(home,"entry"),directory=join(home,"mesh"),worktree=build(),now=Date.now(),old=now-2_000_000,fresh=now-60_000;
 mkdirSync(directory,{recursive:true});mkdirSync(entry,{recursive:true});writeFileSync(join(entry,"entry.json"),JSON.stringify({version:1,worktree,bootVersion:30}));
 const tests=join(worktree,".cache","command");file(join(tests,"big-old","x.bin"),policy.worktreeCacheMinimumBytes+1,old);file(join(tests,"small-old","x.bin"),1000,old);file(join(tests,"big-fresh","x.bin"),policy.worktreeCacheMinimumBytes+1,fresh);
 for(const name of ["big-old","small-old"])age(join(tests,name),old);age(join(tests,"big-fresh"),fresh);
 const ledger=join(worktree,...meshPolicyV1.disk.cacheLedger);mkdirSync(dirname(ledger),{recursive:true});
 writeFileSync(ledger,JSON.stringify({roots:{native:{directory:".cache"}},areas:[{id:"command-store",root:"native",kind:"tree",directory:"command",collect:{unusedAgeMs:604800000,quietMs:3600000,custody:"quiet"}}]}));
 const environment={...process.env,HOME:home,SEMIO_FLEET_ENTRY_DIR:entry,SEMIO_FLEET_MESH_DIR:directory,XDG_DATA_HOME:join(home,"nowhere"),XDG_CACHE_HOME:join(home,".cache"),LOCALAPPDATA:join(home,"AppData","Local")},floor=24*GIB;
 meshCollectV1(directory,"macos",environment,floor,now,{...noRealCommands,free:()=>floor+GIB});
 expect(existsSync(join(tests,"big-old"))).toBe(true);
 meshCollectV1(directory,"macos",environment,floor,now,{...noRealCommands,free:()=>10*GIB});
 expect(existsSync(join(tests,"big-old"))).toBe(false);expect(existsSync(join(tests,"small-old"))).toBe(true);expect(existsSync(join(tests,"big-fresh"))).toBe(true);
});

test("a process that only has its working directory inside does not block, and the result names it as not blocking in both languages",()=>{
 const worktree=build(),root=join(worktree,".cache","b"),seen:EmergencyRowV1[]=[];
 const {ports}=fake(worktree,{rows:[{pid:61683,command:"bun",fd:"cwd",path:join(root,"p","m",".gis","u")}]});
 const done=emergencyCollectV1(request(worktree),ports,row=>seen.push(row));
 const row=done.rows.find(item=>item.id==="products")!;
 expect(row.state).toBe("removed");expect(existsSync(join(root,"p"))).toBe(false);
 const notice=meshNoticeV1(row.cwd!.key,row.cwd!.params);
 expect(notice.en).toContain("61683 bun");expect(notice.en).toContain("Not blocking");expect(notice.de).toContain("Blockiert products nicht");
 const open=build(),kept=emergencyCollectV1(request(open),fake(open,{rows:[{pid:5,command:"bun",fd:"cwd",path:join(open,".cache","b","p","m")},{pid:5,command:"bun",fd:"8",path:join(open,".cache","b","p","m","a.bin")},{pid:6,command:"x",fd:"txt",path:join(open,".cache","b","n","m","b.bin")}]}).ports);
 expect(states(kept.rows)).toMatchObject({products:"kept",nx:"kept"});
});

const warden=(import.meta.dirname+"/../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧬️schema/🔣️.json");
test("the declared critical patterns are those of the memory warden",()=>{
 const sch=JSON.parse(readFileSync(warden,"utf8")).definitions;
 expect(policy.critical.roots).toEqual(sch.Roots.const);expect(policy.critical.never).toEqual(sch.Never.const);
 expect(policy.critical.identities).toEqual(sch.Identities.const.filter((row:string)=>!row.includes("<browsers>")));
});

const critical=(worktree:string,rows:{pid:number;command:string;fd?:string;path:string}[],table:{pid:number;parent:number;command:string}[],extra:Partial<EmergencyPortsV1>={})=>{
 const base=fake(worktree,{rows}),killed:string[]=[],live=new Set(table.map(row=>row.pid));
 return{killed,ports:{...base.ports,table:()=>table,free:()=>1*GIB,wait:()=>{},signal:(pid:number,name:string)=>{killed.push(`${name} ${pid}`);if(name==="SIGKILL")live.delete(pid);return true;},alive:(pid:number)=>live.has(pid),...extra} as EmergencyPortsV1};
};

test("below the critical floor repository work that blocks a partition is ended, SIGTERM then SIGKILL, and the partition goes in the same collect",()=>{
 const worktree=build(),root=join(worktree,".cache","b"),audit:Record<string,unknown>[]=[];
 const {ports,killed}=critical(worktree,[{pid:200,command:"bun",fd:"3",path:join(root,"p","m","a.bin")}],[{pid:1,parent:0,command:"/sbin/launchd"},{pid:200,parent:1,command:`${worktree}/.cache/b/t/m/bun/x/bun run ${worktree}/s.ts`}]);
 const done=emergencyCollectV1(request(worktree,{volumeBytes:200*GIB,audit:(row:Record<string,unknown>)=>audit.push(row),policy:{...policy,critical:{...policy.critical,graceMilliseconds:1,waitMilliseconds:1}}}),ports);
 const row=done.rows.find(item=>item.id==="products")!;
 expect(killed).toEqual(["SIGTERM 200","SIGKILL 200"]);expect(row.state).toBe("removed");expect(existsSync(join(root,"p"))).toBe(false);
 expect(row.cancelled).toEqual([expect.objectContaining({pid:200,bytes:row.bytes})]);
 expect(audit).toEqual([expect.objectContaining({event:"emergency-cancelled",pid:200,partition:"products"})]);
 const note=meshNoticeV1("mesh.emergency-cancelled",{free:"1",critical:"4",pid:200,command:"bun",name:"products",size:"0 GiB"});
 expect(note.en).toContain("critical floor");expect(note.de).toContain("kritischen Untergrenze");
});

test("a foreign holder is never ended, and above the critical floor nothing is ended at all",()=>{
 const worktree=build(),root=join(worktree,".cache","b"),holder=[{pid:300,command:"bun",fd:"3",path:join(root,"p","m","a.bin")}];
 const table=[{pid:1,parent:0,command:"/sbin/launchd"},{pid:299,parent:1,command:"/Applications/Claude.app/Contents/MacOS/claude"},{pid:300,parent:299,command:`${worktree}/.cache/b/t/m/bun/x/bun ${worktree}/s.ts`}];
 const {ports,killed}=critical(worktree,holder,table),done=emergencyCollectV1(request(worktree,{volumeBytes:200*GIB}),ports);
 expect(killed).toEqual([]);expect(done.rows.find(item=>item.id==="products")).toMatchObject({state:"kept",key:"mesh.emergency-foreign"});expect(existsSync(join(root,"p"))).toBe(true);
 const hard=build(),repoTable=[{pid:1,parent:0,command:"/sbin/launchd"},{pid:300,parent:1,command:`${hard}/.cache/b/t/m/bun/x/bun ${hard}/s.ts`}],between=critical(hard,[{pid:300,command:"bun",fd:"3",path:join(hard,".cache","b","p","m","a.bin")}],repoTable,{free:()=>10*GIB});
 const out=emergencyCollectV1(request(hard,{volumeBytes:200*GIB}),between.ports);
 expect(between.killed).toEqual([]);expect(out.rows.find(item=>item.id==="products")).toMatchObject({state:"kept",key:"mesh.emergency-held"});
});

test("a holder that survives SIGKILL keeps the partition and is reported",()=>{
 const worktree=build(),root=join(worktree,".cache","b"),table=[{pid:1,parent:0,command:"/sbin/launchd"},{pid:200,parent:1,command:`${worktree}/.cache/b/t/m/bun/x/bun ${worktree}/s.ts`}];
 const {ports}=critical(worktree,[{pid:200,command:"bun",fd:"3",path:join(root,"p","m","a.bin")}],table,{alive:()=>true}),audit:Record<string,unknown>[]=[];
 const done=emergencyCollectV1(request(worktree,{volumeBytes:200*GIB,audit:(row:Record<string,unknown>)=>audit.push(row),policy:{...policy,critical:{...policy.critical,graceMilliseconds:1,waitMilliseconds:1}}}),ports);
 expect(done.rows.find(item=>item.id==="products")).toMatchObject({state:"kept",key:"mesh.emergency-cancel-failed"});expect(existsSync(join(root,"p"))).toBe(true);expect(audit[0]).toMatchObject({event:"emergency-cancel-failed"});
});

test("below the critical floor repository work that only has its working directory in a mounted volume is ended so the volume can be released",()=>{
 const worktree=build(),root=join(worktree,".cache","b"),mount={device:"/dev/disk9s1",path:join(root,"p","m")};
 file(join(root,"p","backing.img"),2000);
 const table=[{pid:1,parent:0,command:"/sbin/launchd"},{pid:200,parent:1,command:`${worktree}/.cache/b/t/m/bun/x/bun ${worktree}/s.ts`},{pid:300,parent:1,command:"/bin/zsh -l"}];
 const calls:string[]=[];let freed=false;
 const {ports,killed}=critical(worktree,[{pid:200,command:"bun",fd:"cwd",path:join(root,"p","m","dir")},{pid:300,command:"zsh",fd:"cwd",path:join(root,"p","m")}],table,{mounts:()=>[mount],umount:device=>{calls.push(device);return killed.includes("SIGKILL 200")||freed;}});
 const done=emergencyCollectV1(request(worktree,{volumeBytes:200*GIB,policy:{...policy,backingMinimumBytes:1000,critical:{...policy.critical,graceMilliseconds:1,waitMilliseconds:1}}}),ports);
 expect(killed).toContain("SIGKILL 200");expect(killed.some(entry=>entry.endsWith(" 300"))).toBe(false);
 expect(done.rows.find(item=>item.id==="products")!.cancelled).toEqual([expect.objectContaining({pid:200})]);
 expect(calls).toEqual(["/dev/disk9s1"]);
});

test("a stale build view is removed below the hard floor after 30 minutes when no process holds it, and kept above it",()=>{
 const home=temporary(),entry=join(home,"entry"),directory=join(home,"mesh"),worktree=build(),now=Date.now();
 mkdirSync(directory,{recursive:true});mkdirSync(entry,{recursive:true});writeFileSync(join(entry,"entry.json"),JSON.stringify({version:1,worktree,bootVersion:30}));
 const views=join(home,".l"),old=join(views,"a.checkout"),young=join(views,"b.checkout"),held=join(views,"c.checkout");
 for(const [path,at] of [[old,now-2_400_000],[young,now-300_000],[held,now-2_400_000]] as const){file(join(path,"x.bin"),100,at);age(path,at);}
 const environment={...process.env,HOME:home,SEMIO_FLEET_ENTRY_DIR:entry,SEMIO_FLEET_MESH_DIR:directory,XDG_DATA_HOME:join(home,"nowhere"),XDG_CACHE_HOME:join(home,".cache"),LOCALAPPDATA:join(home,"AppData","Local")},floor=24*GIB,rows=[{pid:41,command:"bun",fd:"3",path:join(held,"x.bin")}];
 meshCollectV1(directory,"macos",environment,floor,now,{...noRealCommands,free:()=>floor+GIB,emergency:{...noRealCommands.emergency,open:()=>rows}});
 expect([old,young,held].map(path=>existsSync(path))).toEqual([true,true,true]);
 meshCollectV1(directory,"macos",environment,floor,now,{...noRealCommands,free:()=>10*GIB,emergency:{...noRealCommands.emergency,open:()=>rows}});
 expect([old,young,held].map(path=>existsSync(path))).toEqual([false,true,true]);
});
