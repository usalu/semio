/** 🧽️ Contract: below the hard floor the gate thins local snapshots, empties only the closed list of rebuildable tool caches that nothing holds and nothing wrote to for the idle time, and removes only old lost-and-found rounds and run records that nothing holds; the vectors of the JSON fixture are language-agnostic and the Python oracle plays the same fixture.
 * @see ../🟨️.mjs
 * @see ./🐍️oracle/🐍️.py */
import{afterEach,expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{createHash}from"node:crypto";
import{existsSync,mkdirSync,mkdtempSync,rmSync,symlinkSync,utimesSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{reclaimCacheAppliesV1,reclaimCachesV1,reclaimLeftoversV1,reclaimOverlayHoldersV1,reclaimOverlayVerdictV1,reclaimOverlayVolumeV1,reclaimPortsV1,reclaimRustContentsV1,reclaimRustVerdictV1,reclaimSnapshotsV1,reclaimThinArgsV1,reclaimVerdictV1}from"../🟨️.mjs";
import type{ReclaimPortsV1,ReclaimRequestV1,ReclaimRowV1}from"../🟨️.d.mts";
import{emergencyPortsV1}from"../../🟨️.mjs";
import{meshCollectV1,meshNoticeV1,meshPolicyV1,meshSchemaV1}from"../../../🟨️.mjs";
import{compileJsonSchemaSubset}from"../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import vectors from"./🧫️fixtures/🔣️.json"with{type:"json"};

const GIB=2**30,DAY=86_400_000,here=import.meta.dirname,policy=meshPolicyV1.disk.emergency,scratch:string[]=[];
const temporary=()=>{const path=mkdtempSync(join(tmpdir(),"reclaim-"));scratch.push(path);return path;};
afterEach(()=>{for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});});
const age=(path:string,ageMs:number)=>{const time=new Date(Date.now()-ageMs);utimesSync(path,time,time);};
const touch=(path:string,ageMs:number)=>{mkdirSync(join(path,".."),{recursive:true});writeFileSync(path,Buffer.alloc(8192,1));age(path,ageMs);};
const ports=(extra:Record<string,unknown>={}):ReclaimPortsV1=>({...reclaimPortsV1(emergencyPortsV1(policy,()=>2*GIB),policy),open:()=>[],free:()=>2*GIB,...extra} as ReclaimPortsV1);
const request=(home:string,extra:Partial<ReclaimRequestV1>={}):ReclaimRequestV1=>({policy,home,worktree:home,platform:"darwin",floorBytes:24*GIB,targetBytes:100*GIB,nowMs:Date.now(),deadline:Date.now()+60_000,...extra});

test("thinning arguments, the verdict, the platform filter and the closed list play the shared vectors",()=>{
 for(const row of vectors.thin)expect(reclaimThinArgsV1(row.policy,row.free,row.target),row.name).toEqual(row.expect);
 for(const row of vectors.verdict)expect(reclaimVerdictV1({holders:row.holders,partial:row.partial,newestMs:row.newestMs,nowMs:row.nowMs},row.age),row.name).toBe(row.expect);
 for(const row of vectors.applies)expect(reclaimCacheAppliesV1({platforms:row.platforms??undefined},row.platform)).toBe(row.expect);
 expect(policy.caches.map(cache=>cache.id).sort()).toEqual([...vectors.closedList.ids].sort());
 expect({lost:policy.lost,runs:policy.runs,age:policy.cacheAgeMilliseconds}).toEqual({lost:vectors.closedList.lost,runs:vectors.closedList.runs,age:vectors.closedList.cacheAgeMilliseconds});
 for(const [id,path] of Object.entries(vectors.closedList.required))expect(policy.caches.find(cache=>cache.id===id)?.path).toEqual(path);
 expect(policy.snapshots).toMatchObject({command:"tmutil",mount:"/",urgency:4});
});

test("the Python oracle plays the same fixture without a mismatch",()=>{
 const ran=spawnSync("python3",["-I",join(here,"🐍️oracle","🐍️.py")],{encoding:"utf8"});
 expect(ran.stdout.trim()).toBe("");
 expect(ran.status).toBe(0);
});

test("snapshot thinning asks tmutil for what is missing and reports what came back; no snapshots or a failure is reported, not hidden",()=>{
 let free=2*GIB;const calls:string[][]=[],say:ReclaimRowV1[]=[];
 const good=ports({free:()=>free,dates:()=>["2026-12-16-101010","2026-12-17-020202"],thin:(args:string[])=>{calls.push(args);free+=6*GIB;return {status:0,error:""};}});
 const done=reclaimSnapshotsV1(request("/h"),good,row=>say.push(row));
 expect(calls).toEqual([["thinlocalsnapshots","/",String(Math.min(policy.snapshots.maximumBytes,98*GIB)),"4"]]);
 expect(done.bytes).toBe(6*GIB);
 expect(say[0]).toMatchObject({id:"local-snapshots",kind:"snapshots",state:"thinned",freedBytes:6*GIB,key:"mesh.emergency-thinned"});
 expect(reclaimSnapshotsV1(request("/h"),ports({dates:()=>[]})).rows[0]).toMatchObject({state:"absent",key:"mesh.emergency-thin-none"});
 expect(reclaimSnapshotsV1(request("/h"),ports({dates:()=>["2026-12-16-101010"],thin:()=>({status:1,error:"boom"})})).rows[0]).toMatchObject({state:"failed",params:{error:"boom"}});
});

test("snapshot thinning does nothing above the floor, off macOS, and only plans in a dry run",()=>{
 const spy=ports({free:()=>30*GIB,dates:()=>["2026-12-16-101010"],thin:()=>{throw Error("must not run");}});
 expect(reclaimSnapshotsV1(request("/h"),spy).active).toBe(false);
 expect(reclaimSnapshotsV1(request("/h",{platform:"linux"}),ports({thin:()=>{throw Error("must not run");}})).active).toBe(false);
 const dry=reclaimSnapshotsV1(request("/h",{dryRun:true}),ports({dates:()=>["2026-12-16-101010"],thin:()=>{throw Error("must not run");}}));
 expect(dry.rows[0].state).toBe("would-remove");
});

test("tool caches: idle and unheld ones are emptied, young and held ones stay, nothing outside the list is touched",()=>{
 const home=temporary();
 for(const row of vectors.caches){touch(join(home,...row.path,"f.bin"),row.ageMinutes*60_000);age(join(home,...row.path),row.ageMinutes*60_000);}
 touch(join(home,"Documents","keep.txt"),99*DAY);touch(join(home,"Library","Caches","UnknownApp","x"),99*DAY);
 const holders=vectors.caches.filter(row=>row.held).map(row=>({pid:77,command:"bun",fd:"4",path:join(home,...row.path,"f.bin")}));
 const rows:ReclaimRowV1[]=[],done=reclaimCachesV1(request(home),ports({open:()=>holders}),row=>rows.push(row));
 for(const row of vectors.caches)expect(rows.find(item=>item.id===row.id)?.state==="removed"?"removed":"kept",row.id).toBe(row.expect);
 for(const row of vectors.caches)expect(existsSync(join(home,...row.path,"f.bin")),row.id).toBe(row.expect!=="removed");
 expect(existsSync(join(home,"Documents","keep.txt"))).toBe(true);
 expect(existsSync(join(home,"Library","Caches","UnknownApp","x"))).toBe(true);
 expect(done.bytes).toBeGreaterThan(0);
 expect(rows.find(row=>row.id==="bun-install")?.key).toBe("mesh.emergency-held");
 expect(rows.find(row=>row.id==="npm")?.key).toBe("mesh.emergency-cache-young");
});

test("tool caches: holders that cannot be read keep every cache, a link is never followed, the other platform is skipped",()=>{
 const home=temporary(),outside=temporary();touch(join(home,".npm","_cacache","a"),99*DAY);touch(join(outside,"victim"),99*DAY);
 mkdirSync(join(home,".bun","install"),{recursive:true});
 const unknown=reclaimCachesV1(request(home),ports({open:()=>null}));
 expect(unknown.rows.map(row=>row.key)).toEqual(["mesh.emergency-holders-unknown"]);
 expect(existsSync(join(home,".npm","_cacache","a"))).toBe(true);
 require("node:fs").symlinkSync(outside,join(home,".bun","install","cache"));
 const linked=reclaimCachesV1(request(home),ports({open:()=>[]}));
 expect(linked.rows.find(row=>row.id==="bun-install")?.key).toBe("mesh.emergency-cache-link");
 expect(existsSync(join(outside,"victim"))).toBe(true);
 const linux=reclaimCachesV1(request(home,{platform:"linux"}),ports({open:()=>[]}));
 expect(linux.rows.map(row=>row.id)).not.toContain("homebrew");
});

test("the provisioning leftover of the home folder goes only for the origin of this joined machine, without a checkout, unheld and idle for the declared days",()=>{
 expect(policy.setup).toEqual(vectors.closedList.setup);
 for(const row of vectors.setup.cases){
  const home=temporary(),worktree=join(home,"w"),path=join(home,row.folder);
  mkdirSync(join(worktree,".cache","f"),{recursive:true});
  if(row.joined)writeFileSync(join(worktree,".cache","f","machine.json"),JSON.stringify({origin:row.origin,group:"g1"}));
  if(row.link){mkdirSync(join(home,"elsewhere"),{recursive:true});touch(join(home,"elsewhere","f"),row.ageDays*DAY);symlinkSync(join(home,"elsewhere"),path);}
  else{touch(join(path,"bootstrap.tar"),row.ageDays*DAY);age(path,row.ageDays*DAY);if(row.git)mkdirSync(join(path,".git"),{recursive:true});}
  const holders=row.held?[{pid:7,command:"tar",fd:"3",path:join(path,"bootstrap.tar")}]:[],rows:ReclaimRowV1[]=[];
  reclaimLeftoversV1(request(home,{worktree}),ports({open:()=>holders}),entry=>rows.push(entry));
  expect(existsSync(path)||row.link,row.name).toBe(row.expect!=="removed");
  expect(rows.filter(entry=>entry.id==="setup").map(entry=>entry.state),row.name).toEqual(row.expect==="removed"?["removed"]:row.joined&&row.folder==="semio-g1-m02-setup"&&!row.link?["kept"]:[]);
 }
 const home=temporary(),worktree=join(home,"w");mkdirSync(join(worktree,".cache","f"),{recursive:true});writeFileSync(join(worktree,".cache","f","machine.json"),JSON.stringify({origin:"g1-m02"}));touch(join(home,"semio-g1-m02-setup","a"),9*DAY);age(join(home,"semio-g1-m02-setup"),9*DAY);
 const rows:ReclaimRowV1[]=[];reclaimLeftoversV1(request(home,{worktree,dryRun:true}),ports(),row=>rows.push(row));
 expect(existsSync(join(home,"semio-g1-m02-setup"))).toBe(true);expect(rows).toMatchObject([{id:"setup",state:"would-remove",key:"mesh.emergency-setup-would"}]);
 expect(meshNoticeV1("mesh.emergency-setup-removed",{name:"n",size:"1 MiB",days:"3",origin:"g1-m02"}).de).toContain("beigetreten");
});

test("lost-and-found rounds and run records: old unheld entries go, young and held ones stay",()=>{
 const worktree=temporary(),root=join(worktree,".cache","f","lost");
 const content=Buffer.alloc(8192,1),sha=createHash("sha256").update(content).digest("hex"),store=join(worktree,"store");
 mkdirSync(join(store,"v1","origins","g1-m01","segments"),{recursive:true});writeFileSync(join(store,"v1","origins","g1-m01","segments","000000000001.jsonl"),`${JSON.stringify({version:1,hlc:"1699000000000-000000-g1-m01",operation:"put",path:"w/x",sha256:sha,bytes:content.length,executable:false,base:null})}\n`);
 mkdirSync(join(worktree,".cache","f"),{recursive:true});writeFileSync(join(worktree,".cache","f","machine.json"),JSON.stringify({storeRoot:store}));
 for(const row of vectors.leftovers.children){
  touch(join(root,row.name,"f"),row.ageDays*DAY);
  writeFileSync(join(root,row.name,".lost.json"),JSON.stringify({version:1,path:`w/${row.name}`,hlc:"1699000000000-000000-g1-m06",origin:"g1-m06",name:"f",bytes:content.length,sha256:sha}));age(join(root,row.name,".lost.json"),row.ageDays*DAY);
  age(join(root,row.name),row.ageDays*DAY);
 }
 touch(join(worktree,".cache","f","runs","old-run","log"),9*DAY);age(join(worktree,".cache","f","runs","old-run"),9*DAY);touch(join(worktree,".cache","f","runs","new-run","log"),0);
 const holders=vectors.leftovers.children.filter(row=>row.held).map(row=>({pid:5,command:"x",fd:"3",path:join(root,row.name,"f")}));
 const rows:ReclaimRowV1[]=[];reclaimLeftoversV1(request(worktree,{worktree}),ports({open:()=>holders}),row=>rows.push(row));
 for(const row of vectors.leftovers.children)expect(existsSync(join(root,row.name)),row.name).toBe(row.expect!=="removed");
 expect(existsSync(join(worktree,".cache","f","runs","old-run"))).toBe(false);
 expect(existsSync(join(worktree,".cache","f","runs","new-run"))).toBe(true);
 expect(rows.map(row=>row.id).sort()).toEqual(["lost","runs"]);
 expect(rows.find(row=>row.id==="lost")).toMatchObject({kind:"lost",state:"removed",params:{removed:"2",kept:"3"}});
});

test("collect below the floor runs the new tiers in order, reports them in the schema and keeps them out above the floor",()=>{
 const home=temporary(),directory=temporary();touch(join(home,".npm","_cacache","a"),99*DAY);age(join(home,".npm","_cacache"),99*DAY);age(join(home,".npm"),99*DAY);touch(join(home,".cache","f","lost","old","f"),99*DAY);age(join(home,".cache","f","lost","old"),99*DAY);
 const environment={HOME:home,TMPDIR:join(home,"tmp")};let free=2*GIB;const thin:string[][]=[];
 const result=meshCollectV1(directory,"macos",environment,24*GIB,Date.now(),{free:()=>free,emergency:{open:()=>[]},reclaim:{dates:()=>["2026-12-16-101010"],thin:(args:string[])=>{thin.push(args);free+=GIB;return {status:0,error:""};}}} as never) as {emergency:{id:string;kind:string;state:string}[];planned:string[];steps:{name:string;tier:number}[]};
 expect(result.planned.slice(-5)).toEqual(["local-snapshots","tool-caches","replica-leftovers","repository-partitions","rust-contents"]);
 expect(result.planned[0]).toBe("overlay-volume");
 expect(result.emergency.find(row=>row.id==="npm")).toMatchObject({kind:"cache",state:"removed"});
 expect(existsSync(join(home,".npm","_cacache","a"))).toBe(false);
 if(process.platform==="darwin")expect(thin.length).toBe(1);
 expect(compileJsonSchemaSubset({$ref:"#/definitions/CollectResult"},meshSchemaV1).validate(result)).toEqual([]);
 touch(join(home,".npm","_cacache","b"),99*DAY);age(join(home,".npm","_cacache"),99*DAY);
 const above=meshCollectV1(directory,"macos",environment,24*GIB,Date.now(),{free:()=>100*GIB,emergency:{open:()=>[]}} as never) as {emergency:unknown[]};
 expect(above.emergency).toEqual([]);
 expect(existsSync(join(home,".npm","_cacache","b"))).toBe(true);
});

const rustWorld=()=>{
 const worktree=temporary(),base=join(worktree,".cache","b","r","m"),entry=(path:string,ageMs:number)=>{touch(join(base,...path.split("/"),"f"),ageMs);age(join(base,...path.split("/")),ageMs);};
 mkdirSync(join(worktree,".cache","b","c"),{recursive:true});
 for(const name of ["old-lane","held-lane","young-lane","inside-lane"])entry(`u/l/${name}`,name==="young-lane"?60_000:3*3_600_000);
 touch(join(base,"u","l","inside-lane","fresh"),60_000);
 entry("b/r/s/old-session",3*3_600_000);entry("t/r/s/old-session",3*3_600_000);entry("t/r/s/new-session",1000);
 touch(join(base,"cargo","registry","keep"),3*3_600_000);touch(join(base,"u","sealed","keep"),3*3_600_000);
 return {worktree,base};
};

test("the Rust compiler partition contents play the shared vectors and the policy is the one of the oracle",()=>{
 for(const row of vectors.rust.verdicts)expect(reclaimRustVerdictV1(row as never,row.idle),row.name).toBe(row.expect);
 expect(policy.rustContents).toEqual(vectors.rust.policy);
});

test("Rust compiler partition contents: idle unheld sessions and lanes go, young, written-inside and held ones, cargo and the sealed units stay, the row is valid",()=>{
 const {worktree,base}=rustWorld(),rows:ReclaimRowV1[]=[],held=[{pid:9,command:"cargo",fd:"3",path:join(base,"u","l","held-lane","f")}];
 const done=reclaimRustContentsV1(request(worktree,{worktree}),ports({open:()=>held}),row=>rows.push(row));
 expect(done.active).toBe(true);
 for(const [path,exists] of [["u/l/old-lane",false],["u/l/held-lane",true],["u/l/young-lane",true],["u/l/inside-lane",true],["b/r/s/old-session",false],["t/r/s/old-session",false],["t/r/s/new-session",true],["cargo/registry/keep",true],["u/sealed/keep",true]] as const)expect(existsSync(join(base,...path.split("/"))),path).toBe(exists);
 expect(rows.map(row=>row.id)).toEqual(["rust-build-sessions","rust-target-sessions","rust-unit-lanes"]);
 expect(rows.find(row=>row.id==="rust-unit-lanes")).toMatchObject({kind:"rust-contents",state:"removed",params:{removed:"1",kept:"3",minutes:"30"}});
 expect(done.bytes).toBeGreaterThan(0);
 expect(rows.at(-1)?.params.left).toContain("left / übrig: ");expect(rows.at(-1)?.params.left).toContain("cargo");
 expect(meshNoticeV1(rows.at(-1)!.key,rows.at(-1)!.params).de).toContain("übrig");
 expect(rows.every(row=>meshNoticeV1(row.key,row.params).en.includes("Rust"))).toBe(true);
 expect(compileJsonSchemaSubset({$ref:"#/definitions/CollectResult"},meshSchemaV1).validate({floorBytes:1,freeBeforeBytes:1,freeAfterBytes:1,freedBytes:0,reached:false,steps:[],planned:[],remaining:[],blocked:[],images:[],outputs:[],emergency:rows.map(row=>({id:row.id,kind:row.kind,bytes:row.bytes,freedBytes:row.freedBytes,state:row.state,notice:meshNoticeV1(row.key,row.params)}))})).toEqual([]);
});

test("Rust compiler partition contents: above the floor, with unreadable holders or leases, in a dry run and when cancelled nothing is removed",()=>{
 const {worktree,base}=rustWorld(),old=join(base,"u","l","old-lane");
 expect(reclaimRustContentsV1(request(worktree,{worktree}),ports({free:()=>30*GIB})).active).toBe(false);
 expect(reclaimRustContentsV1(request(worktree,{worktree}),ports({open:()=>null})).rows.every(row=>row.state==="kept"||row.state==="removed"&&row.params.removed==="0")).toBe(true);
 expect(existsSync(old)).toBe(true);
 const dry=reclaimRustContentsV1(request(worktree,{worktree,dryRun:true}),ports());
 expect(dry.rows.map(row=>row.state)).toEqual(["would-remove","would-remove","would-remove"]);expect(existsSync(old)).toBe(true);
 reclaimRustContentsV1(request(worktree,{worktree,cancelled:()=>true}),ports());expect(existsSync(old)).toBe(true);
 expect(reclaimRustContentsV1(request(join(worktree,"absent"),{worktree:join(worktree,"absent")}),ports()).active).toBe(false);
 const link=join(base,"u","l","link-lane");symlinkSync(join(base,"cargo"),link);age(link,3*3_600_000);
 reclaimRustContentsV1(request(worktree,{worktree}),ports());expect(existsSync(join(base,"cargo","registry","keep"))).toBe(true);
});

test("the overlay volume verdict and its holders play the shared vectors, and the policy is the one of the oracle",()=>{
 for(const row of vectors.overlay.verdict)expect(reclaimOverlayVerdictV1(row as never),row.name).toBe(row.expect);
 expect(reclaimOverlayHoldersV1(vectors.overlay.holders.rows,vectors.overlay.holders.roots,vectors.overlay.holders.self)).toEqual(vectors.overlay.holders.expect);
 expect(policy.overlayVolume).toMatchObject(vectors.overlay.policy);
});

const overlayWorld=(extra:(home:string)=>Record<string,unknown>=()=>({}),more:(home:string)=>unknown[]=()=>[])=>{
 const home=temporary();mkdirSync(join(home,".lv"),{recursive:true});writeFileSync(join(home,".lv",".semio-overlay-volume"),"1\n");
 for(const name of [".lv.sparseimage",".lv.asif"])writeFileSync(join(home,name),Buffer.alloc(65536,1));
 const state={mounted:true,helper:true},calls:string[]=[];
 const base=ports({
  open:()=>[...state.helper?[{pid:900,command:"diskimages-helper",fd:"3",path:join(home,".lv.sparseimage")}]:[],...more(home)],
  mountsOf:()=>state.mounted?[{device:"/dev/disk9s1",path:join(home,".lv")}]:[],
  umount:(path:string)=>{calls.push("umount "+path);state.mounted=false;rmSync(join(path,".semio-overlay-volume"),{force:true});return true;},
  alive:(pid:number)=>pid===900&&state.helper,signal:(pid:number,name:string)=>{calls.push(`${name} ${pid}`);state.helper=false;return true;},wait:()=>{},
  ...extra(home)
 });
 return {home,state,calls,base};
};

test("the overlay volume: nothing holds it, so it is unmounted with plain umount, the helper that holds the image ends, and both images, the mount folder and the lock go",()=>{
 const {home,calls,base}=overlayWorld(),rows:ReclaimRowV1[]=[];mkdirSync(join(home,".lv.lock"),{recursive:true});
 const done=reclaimOverlayVolumeV1(request(home),base,row=>rows.push(row));
 expect(calls).toEqual([`umount ${join(home,".lv")}`,"SIGTERM 900"]);
 expect(existsSync(join(home,".lv.sparseimage"))||existsSync(join(home,".lv.asif"))).toBe(false);
 expect(existsSync(join(home,".lv.lock"))||existsSync(join(home,".lv"))).toBe(false);
 expect(rows).toHaveLength(1);expect(rows[0]).toMatchObject({id:"overlay-volume",kind:"overlay-volume",state:"removed",key:"mesh.emergency-overlay-removed",bytes:131072,freedBytes:131072});
 expect(done).toMatchObject({active:true,bytes:131072,files:2});
});

test("the overlay volume: a holder, a live land session, a foreign mount, unreadable files, a stranger on the image and a dry run keep every image and say why",()=>{
 const cases:[string,(home:string)=>Record<string,unknown>,(home:string)=>unknown[],string,boolean?,string[]?][]=[
  ["a process holds a file below the mount",()=>({}),home=>[{pid:77,command:"cargo",fd:"3",path:join(home,".lv","o","3f08","s","f")}],"mesh.emergency-overlay-held"],
  ["a working directory below the mount holds it",()=>({}),home=>[{pid:78,command:"zsh",fd:"cwd",path:join(home,".lv","o")}],"mesh.emergency-overlay-held"],
  ["the open files cannot be read",()=>({open:()=>null}),()=>[],"mesh.emergency-holders-unknown"],
  ["a live land session",home=>{mkdirSync(join(home,".lv.lock"),{recursive:true});writeFileSync(join(home,".lv.lock","pid"),"4321");return {alive:()=>true};},()=>[],"mesh.emergency-overlay-land"],
  ["another volume sits at the mount point",home=>{rmSync(join(home,".lv",".semio-overlay-volume"));return {};},()=>[],"mesh.emergency-overlay-foreign"],
  ["a dry run",()=>({}),()=>[],"mesh.emergency-overlay-would",true],
  ["a stranger holds the image after the unmount",()=>({}),home=>[{pid:55,command:"cp",fd:"3",path:join(home,".lv.sparseimage")}],"mesh.emergency-overlay-image-held",false,["umount"]]
 ];
 for(const [name,extra,more,key,dry,calls] of cases){
  const world=overlayWorld(extra,more),rows:ReclaimRowV1[]=[];reclaimOverlayVolumeV1(request(world.home,dry===true?{dryRun:true}:{}),world.base,row=>rows.push(row));
  expect(rows[0]!.key,name).toBe(key);expect(rows[0]!.state,name).toBe(dry===true?"would-remove":"kept");
  expect(world.calls.map(call=>call.split(" ")[0]),name).toEqual(calls??[]);
  expect(existsSync(join(world.home,".lv.sparseimage"))&&existsSync(join(world.home,".lv.asif")),name).toBe(true);
 }
});

test("the overlay volume: a helper that ignores SIGTERM gets SIGKILL after the grace time, and one that survives both keeps the images",()=>{
 const quick={policy:{...policy,overlayVolume:{...policy.overlayVolume,graceMilliseconds:20,detachMilliseconds:20}}};
 let alive=true;const dies=overlayWorld();
 const stubborn=(world:ReturnType<typeof overlayWorld>,survives:boolean)=>({...world.base,alive:()=>alive,open:()=>alive?[{pid:900,command:"diskimages-helper",fd:"3",path:join(world.home,".lv.sparseimage")}]:[],signal:(pid:number,name:string)=>{world.calls.push(`${name} ${pid}`);if(name==="SIGKILL"&&!survives)alive=false;return true;}});
 const rows:ReclaimRowV1[]=[];
 reclaimOverlayVolumeV1(request(dies.home,quick),stubborn(dies,false),row=>rows.push(row));
 expect(dies.calls).toEqual([`umount ${join(dies.home,".lv")}`,"SIGTERM 900","SIGKILL 900"]);expect(rows[0]!.state).toBe("removed");
 alive=true;const keeps=overlayWorld(),kept:ReclaimRowV1[]=[];
 reclaimOverlayVolumeV1(request(keeps.home,quick),stubborn(keeps,true),row=>kept.push(row));
 expect(kept[0]).toMatchObject({state:"failed",key:"mesh.emergency-overlay-failed"});expect(existsSync(join(keeps.home,".lv.sparseimage"))).toBe(true);
});

test("the overlay volume: a helper that still holds an image deleted earlier is ended, so the space of the deleted image comes back",()=>{
 const home=temporary();let alive=true;const calls:string[]=[];
 const base=ports({open:()=>alive?[{pid:901,command:"diskimages-helper",fd:"3",path:join(home,".lv.sparseimage")}]:[],mountsOf:()=>[],alive:()=>alive,signal:(pid:number,name:string)=>{calls.push(`${name} ${pid}`);alive=false;return true;},wait:()=>{}});
 const rows:ReclaimRowV1[]=[];reclaimOverlayVolumeV1(request(home),base,row=>rows.push(row));
 expect(calls).toEqual(["SIGTERM 901"]);expect(rows[0]).toMatchObject({state:"removed",key:"mesh.emergency-overlay-detached",params:{holders:"901"}});
 expect(reclaimOverlayVolumeV1(request(home),base).active).toBe(false);
});

test("the overlay volume: a ghost helper that is gone by the second look is no event",()=>{
 const home=temporary();let looks=0;const calls:string[]=[];
 const base=ports({open:()=>++looks===1?[{pid:902,command:"diskimages-helper",fd:"3",path:join(home,".lv.asif")}]:[],mountsOf:()=>[],signal:(pid:number,name:string)=>{calls.push(`${name} ${pid}`);return true;},wait:()=>{}});
 expect(reclaimOverlayVolumeV1(request(home),base).active).toBe(false);expect(calls).toEqual([]);
});

test("the overlay volume: an unmounted stale image goes without a umount, and nothing is reported when no volume and no image exist or off macOS",()=>{
 const {home,calls,base}=overlayWorld(()=>({mountsOf:()=>[],open:()=>[]})),rows:ReclaimRowV1[]=[];
 expect(reclaimOverlayVolumeV1(request(home),base,row=>rows.push(row)).files).toBe(2);expect(calls).toEqual([]);expect(rows[0]!.state).toBe("removed");
 expect(reclaimOverlayVolumeV1(request(temporary()),ports()).active).toBe(false);
 expect(reclaimOverlayVolumeV1(request(home,{platform:"linux"}),ports()).active).toBe(false);
});

test("collect runs the overlay volume tier whatever the free space is and leaves a volume that a process holds",()=>{
 const home=temporary(),directory=temporary();mkdirSync(join(home,".lv"),{recursive:true});writeFileSync(join(home,".lv",".semio-overlay-volume"),"1\n");writeFileSync(join(home,".lv.sparseimage"),Buffer.alloc(8192,1));
 const result=meshCollectV1(directory,"macos",{HOME:home,TMPDIR:join(home,"tmp")},24*GIB,Date.now(),{free:()=>500*GIB,emergency:{open:()=>[{pid:99,command:"cargo",fd:"3",path:join(home,".lv","x")}],mounts:()=>[{device:"/dev/disk9s1",path:join(home,".lv")}]},reclaim:{mountsOf:()=>[{device:"/dev/disk9s1",path:join(home,".lv")}]}} as never) as {emergency:{id:string;state:string}[];steps:{name:string}[]};
 if(process.platform==="darwin"){expect(result.emergency.find(row=>row.id==="overlay-volume")).toMatchObject({state:"kept"});expect(existsSync(join(home,".lv.sparseimage"))).toBe(true);}
 expect(compileJsonSchemaSubset({$ref:"#/definitions/CollectResult"},meshSchemaV1).validate(result)).toEqual([]);
});
