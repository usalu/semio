
test("the reclaim thresholds are derived from the gate floor, never declared below it, and the image floor is gone from the policy",()=>{
 const policy=meshPolicyV1.disk as Record<string,unknown>&typeof meshPolicyV1.disk,{trigger,target}=meshReclaimV1(policy.floorBytes);
 expect(policy).not.toHaveProperty("imageFloorBytes");
 expect(trigger).toBeGreaterThan(policy.floorBytes);expect(target).toBeGreaterThan(trigger);
 expect(meshReclaimV1(100)).toEqual({trigger:100+policy.reclaimTriggerMarginBytes,target:100+policy.reclaimTargetMarginBytes});
});

test("collect retires build images whenever the free space is below the gate floor plus its margin, stops at the target above the floor and never touches a held or recently written image",()=>{
 const GIB=2**30,floor=24*GIB,{trigger,target}=meshReclaimV1(floor);
 const build=()=>{
  const home=temporary(),entry=join(home,"entry"),worktree=join(home,"wt"),directory=join(home,"mesh"),environment={...process.env,HOME:home,SEMIO_FLEET_ENTRY_DIR:entry,SEMIO_FLEET_MESH_DIR:directory,XDG_DATA_HOME:join(home,"nowhere")};
  mkdirSync(directory,{recursive:true});mkdirSync(entry,{recursive:true});writeFileSync(join(entry,"entry.json"),JSON.stringify({version:1,worktree,bootVersion:30}));
  const days:Record<string,number>={held:6,a:5,b:4,c:3,quiet:0},image=(name:string)=>join(worktree,".cache","b",name,"fixed.dmg");
  for(const [name,age] of Object.entries(days)){const base=join(worktree,".cache","b",name);mkdirSync(join(base,"m"),{recursive:true});writeFileSync(join(base,"fixed.dmg"),"x".repeat(100_000));const at=new Date(Date.now()-age*DAY);utimesSync(join(base,"fixed.dmg"),at,at);}
  const free=(start:number,step:number)=>()=>start+step*Object.keys(days).filter(name=>!existsSync(image(name))).length;
  return {directory,environment,image,ports:(start:number,step:number)=>({free:free(start,step),mounted:(mount:string)=>mount.includes("/held/"),open:(mount:string)=>mount.includes("/held/")?[4242]:[],detach:()=>true})};
 };
 const between=build(),result=meshCollectV1(between.directory,"macos",between.environment,floor,Date.now(),between.ports(floor+GIB,2*GIB));
 expect(floor+GIB).toBeLessThan(trigger);
 expect(result.images.map(row=>[row.name,row.state])).toEqual([["held","held"],["a","removed"],["b","removed"],["c","removed"]]);
 expect(between.image("held")&&existsSync(between.image("held"))&&existsSync(between.image("quiet"))).toBe(true);
 expect(existsSync(between.image("a"))||existsSync(between.image("b"))||existsSync(between.image("c"))).toBe(false);
 expect(result.reached).toBe(true);
 const stops=build(),stopped=meshCollectV1(stops.directory,"macos",stops.environment,floor,Date.now(),stops.ports(floor+GIB,4*GIB));
 expect(stopped.images.map(row=>[row.name,row.state])).toEqual([["held","held"],["a","removed"]]);
 expect(existsSync(stops.image("b"))&&existsSync(stops.image("c"))).toBe(true);
 expect(stopped.freeAfterBytes!).toBeGreaterThanOrEqual(target);
 const above=build(),none=meshCollectV1(above.directory,"macos",above.environment,floor,Date.now(),above.ports(trigger,2*GIB));
 expect(none.images).toEqual([]);expect(existsSync(above.image("a"))).toBe(true);
});

test("collect removes the stale ledger trees of the worktree cache below the reclaim trigger and keeps what a live owner, a lease, a sqlite custody or a recent write holds",()=>{
 const GIB=2**30,floor=24*GIB,home=temporary(),entry=join(home,"entry"),worktree=join(home,"wt"),directory=join(home,"mesh"),environment={...process.env,HOME:home,SEMIO_FLEET_ENTRY_DIR:entry,SEMIO_FLEET_MESH_DIR:directory,XDG_DATA_HOME:join(home,"nowhere")};
 mkdirSync(directory,{recursive:true});mkdirSync(entry,{recursive:true});writeFileSync(join(entry,"entry.json"),JSON.stringify({version:1,worktree,bootVersion:30}));
 const ledger=join(worktree,...meshPolicyV1.disk.cacheLedger);mkdirSync(join(ledger,".."),{recursive:true});
 const collect=(custody:string,extra:object={})=>({unusedAgeMs:DAY,quietMs:600_000,custody,...extra});
 writeFileSync(ledger,JSON.stringify({roots:{native:{directory:".cache"}},areas:[
  {id:"scratch",root:"native",kind:"tree",directory:"scratch",collect:collect("pid",{units:"^(?<pid>[0-9]+)-[A-Za-z0-9._-]+$"})},
  {id:"command-store",root:"native",kind:"tree",directory:"command",collect:collect("quiet")},
  {id:"locked",root:"native",kind:"tree",directory:"locked",collect:collect("lease",{lease:"x"})},
  {id:"indexed",root:"native",kind:"tree",directory:"indexed",collect:collect("sqlite")},
  {id:"partition",root:"native",kind:"tree",directory:"b/x",collect:collect("quiet")},
  {id:"control",root:"native",kind:"tree",directory:"f",collect:collect("quiet")},
  {id:"escape",root:"native",kind:"tree",directory:"../out",collect:collect("quiet")},
  {id:"never",root:"native",kind:"tree",directory:"never",collect:{unusedAgeMs:null,quietMs:1,custody:"quiet"}}
 ]}));
 const cache=join(worktree,".cache"),made:string[]=[];
 const put=(relative:string,age:number,fresh=false)=>{const path=join(cache,relative);mkdirSync(path,{recursive:true});const file=join(path,"data");writeFileSync(file,"x".repeat(50_000));const at=new Date(Date.now()-age*DAY);utimesSync(file,fresh?new Date():at,fresh?new Date():at);utimesSync(path,at,at);made.push(relative);return path;};
 const gone=[put("scratch/111-dead",3),put("command/old",10)],kept=[put("scratch/222-live",3),put("scratch/nopid",3),put("scratch/333-young",0),put("command/busy",10,true),put("locked/old",30),put("indexed/old",30),put("b/x/old",30),put("f/old",30),put("never/old",30)];
 const ports={free:()=>10*GIB,mounted:()=>false,open:()=>[],detach:()=>true,alive:(pid:number)=>pid===222};
 expect(meshLedgerTreesV1(worktree).map(row=>row.id)).toEqual(["scratch","command-store","never"].filter(id=>id!=="never"));
 const result=meshCollectV1(directory,"macos",environment,floor,Date.now(),ports);
 expect(validate("CollectResult",result)).toBe(true);
 expect(gone.map(path=>existsSync(path))).toEqual([false,false]);
 expect(kept.map(path=>existsSync(path))).toEqual(kept.map(()=>true));
 expect(result.steps.find(step=>step.name==="worktree-cache")).toMatchObject({tier:6,files:2});
 const lines=readFileSync(join(directory,"collect.jsonl"),"utf8").trim().split("\n").map(line=>JSON.parse(line));
 expect(lines.filter((row:{state:string})=>row.state==="ledger-removed").map((row:{path:string})=>row.path).sort()).toEqual(["111-dead","old"]);
 expect(lines.some((row:{state:string;name:string})=>row.state==="step"&&row.name==="worktree-cache")).toBe(true);
 const above=meshCollectV1(directory,"macos",environment,floor,Date.now(),{...ports,free:()=>meshReclaimV1(floor).trigger});
 expect(above.steps).toEqual([]);
});

test("collect stops between steps and entries when cancelled and says so",()=>{
 const GIB=2**30,home=temporary(),entry=join(home,"entry"),worktree=join(home,"wt"),directory=join(home,"mesh"),environment={...process.env,HOME:home,SEMIO_FLEET_ENTRY_DIR:entry,SEMIO_FLEET_MESH_DIR:directory,XDG_DATA_HOME:join(home,"nowhere")};
 mkdirSync(directory,{recursive:true});mkdirSync(entry,{recursive:true});writeFileSync(join(entry,"entry.json"),JSON.stringify({version:1,worktree,bootVersion:30}));
 const ledger=join(worktree,...meshPolicyV1.disk.cacheLedger);mkdirSync(join(ledger,".."),{recursive:true});
 writeFileSync(ledger,JSON.stringify({roots:{native:{directory:".cache"}},areas:[{id:"command-store",root:"native",kind:"tree",directory:"command",collect:{unusedAgeMs:DAY,quietMs:1000,custody:"quiet"}}]}));
 const old=join(worktree,".cache","command","old");mkdirSync(old,{recursive:true});writeFileSync(join(old,"data"),"x");const at=new Date(Date.now()-5*DAY);utimesSync(join(old,"data"),at,at);utimesSync(old,at,at);
 const ports={free:()=>10*GIB,mounted:()=>false,open:()=>[],detach:()=>true};
 const result=meshCollectV1(directory,"macos",environment,24*GIB,Date.now(),{...ports,cancelled:()=>true});
 expect(result.cancelled).toBe(true);expect(result.steps).toEqual([]);expect(existsSync(old)).toBe(true);
 expect(validate("CollectResult",result)).toBe(true);
 const marker=join(directory,"collect.cancel");
 let calls=0;
 const late=meshCollectV1(directory,"macos",environment,24*GIB,Date.now(),{...ports,cancelled:()=>++calls>=3});
 expect(late.cancelled).toBe(true);expect(existsSync(old)).toBe(true);
 expect(marker).toContain("collect.cancel");
 const done=meshCollectV1(directory,"macos",environment,24*GIB,Date.now(),ports);
 expect(done.cancelled).toBeUndefined();expect(existsSync(old)).toBe(false);
});
