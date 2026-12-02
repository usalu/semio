/** 🔒️ Contract: a lane a live command holds is never removed, recycled or rewritten in place by another command: pruning (by age or by surplus) skips it, a capture or refresh of it refuses, a second command takes the next lane of the pool, and two commands that run at once each read a complete tree of their own to the end; the lane of a dead command is reclaimed and a lane in advance form (a generation file instead of a manifest) lives as long as that file is young.
 * @see ../../🔒️lease/🟦️.ts
 * @see ../../🟦️.ts */
import {expect,test} from "bun:test";
import {spawn} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import policy from "../../🔣️.json" with {type:"json"};
import {snapshotRefreshLaneV1} from "../../⏩️advance/🟦️.ts";
import {snapshotCaptureV1,snapshotPruneV1,snapshotTakeLaneV1} from "../../🟦️.ts";

const here=dirname(fileURLToPath(import.meta.url)),main=join(here,"../../🟦️.ts");
const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"semio-lane-"));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};
const age=(path:string,hours:number)=>{const at=new Date(Date.now()-hours*3600_000);utimesSync(path,at,at);};
const lane=(base:string,name:string,hours:number)=>{write(base,`${name}/marker`,name);write(base,`${name}.lane.json`,'{"generation":1}');age(join(base,`${name}.lane.json`),hours);};
const live=(directory:string)=>{const root=join(directory,"live");write(root,"🧰️framework/a/x.ts","export const x=1;\n");write(root,"package.json","{}");return root;};

test("pruning skips a lane a live command holds however old it is or however many lanes exist, and removes a dead command's lane",scratch(directory=>{
 const base=join(directory,"base"),small={...policy,storage:{...policy.storage,maximumLanes:2}} as never;
 for(const [name,hours] of [["held",72],["dead",72],["old",30],["a",3],["b",2],["c",1]] as const)lane(base,name,hours);
 mkdirSync(join(base,"held.lock"),{recursive:true});writeFileSync(join(base,"held.lock/owner"),String(process.ppid));
 mkdirSync(join(base,"dead.lock"),{recursive:true});writeFileSync(join(base,"dead.lock/owner"),"999999");
 const gone=snapshotPruneV1(base,Date.now(),small);
 expect(existsSync(join(base,"held/marker"))).toBe(true);expect(existsSync(join(base,"held.lane.json"))).toBe(true);
 expect(gone).toContain("dead");expect(gone).toContain("old");expect(gone).not.toContain("held");
 expect(existsSync(join(base,"dead"))).toBe(false);expect(existsSync(join(base,"dead.lane.json"))).toBe(false);expect(existsSync(join(base,"dead.lock"))).toBe(false);
 expect(existsSync(join(base,"held.lock"))).toBe(true);
}));

test("a lane in advance form (a generation file and no manifest) lives while that file is young and goes when it is old",scratch(directory=>{
 const base=join(directory,"base");lane(base,"young",1);lane(base,"stale",30);
 expect(snapshotPruneV1(base,Date.now())).toEqual(["stale"]);
 expect(existsSync(join(base,"young/marker"))).toBe(true);
}));

test("a second command takes the next lane of the pool, and neither a capture nor a refresh of the held lane rewrites it",scratch(async directory=>{
 const base=join(directory,"base"),root=live(directory);
 const first=snapshotTakeLaneV1(base,"h95",policy as never,process.ppid),second=snapshotTakeLaneV1(base,"h95");
 expect([first.lane,second.lane,second.busy]).toEqual(["h95","h95-2",true]);
 write(base,"h95/marker","first");write(base,"h95.lane.json",'{"generation":1}');
 await expect(snapshotCaptureV1({root,lane:"h95"},{base,heavyMembers:[],link:async()=>{},sleep:async()=>{}})).rejects.toThrow("snapshot-lane-busy: h95");
 await expect(snapshotRefreshLaneV1({base,lane:"h95",generation:2},{clone:async()=>{throw Error("cloned");}})).rejects.toThrow("snapshot-lane-busy: h95");
 expect(readFileSync(join(base,"h95/marker"),"utf8")).toBe("first");
 const own=await snapshotCaptureV1({root,lane:"h95-2"},{base,heavyMembers:[],link:async()=>{},sleep:async()=>{}});
 expect(own.files).toBe(2);expect(readFileSync(join(base,"h95/marker"),"utf8")).toBe("first");
 second.release();first.release();
}));

const script=`import {readFileSync,writeFileSync} from "node:fs";
const path=process.cwd().split("/🧰️framework")[0]+"/🧰️framework/a/x.ts",first=readFileSync(path,"utf8");
await new Promise(done=>setTimeout(done,Number(process.env.WAIT)));
writeFileSync(process.env.PROBE+"."+process.pid,JSON.stringify({root:process.cwd().split("/🧰️framework")[0],first,last:readFileSync(path,"utf8")}));
`;
const runner=(directory:string,root:string,base:string)=>{
 const file=join(directory,"runner.ts");
 writeFileSync(file,`import {snapshotRunV1} from ${JSON.stringify(main)};
const [root,base]=process.argv.slice(2),environment={...process.env};
for(const name of ["SEMIO_SOURCE_SNAPSHOT","SEMIO_LANGUAGE"])delete environment[name];
const outcome=await snapshotRunV1({root,cwd:root,operation:["cargo"],mode:"root",entry:root+"/child.mjs",arguments:[],environment,lane:"h95"},{base,heavyMembers:[],link:async()=>{},sleep:async()=>{},notice:()=>{}});
process.stdout.write(JSON.stringify({kind:outcome.kind,code:outcome.kind==="spawned"?outcome.code:-1,root:outcome.receipt?.snapshotRoot}));
`);
 return file;
};

test("two commands that run at once read a complete tree of their own to the end, and the one that ends first leaves the other's lane alone",scratch(async directory=>{
 const root=live(directory),base=join(directory,"base"),probe=join(directory,"probe"),file=runner(directory,root,base);
 write(root,"child.mjs",script);
 const start=(wait:number)=>new Promise<{kind:string;code:number;root:string}>(done=>{let out="";const child=spawn(process.execPath,[file,root,base],{env:{...process.env,WAIT:String(wait),PROBE:probe},stdio:["ignore","pipe","inherit"]});child.stdout.on("data",chunk=>{out+=chunk;});child.on("close",()=>done(JSON.parse(out)));});
 const [slow,fast]=await Promise.all([start(2500),start(300)]);
 expect([slow.kind,fast.kind]).toEqual(["spawned","spawned"]);expect(slow.root).not.toBe(fast.root);
 const probes=readdirSync(directory).filter(name=>name.startsWith("probe.")).map(name=>JSON.parse(readFileSync(join(directory,name),"utf8")) as {root:string;first:string;last:string});
 expect(probes).toHaveLength(2);expect(new Set(probes.map(row=>row.root)).size).toBe(2);
 for(const row of probes)expect([row.first,row.last]).toEqual(["export const x=1;\n","export const x=1;\n"]);
}));
