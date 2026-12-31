import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {chmodSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,readlinkSync,realpathSync,rmSync,statSync,symlinkSync,utimesSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {withStageOverlayV1} from "../../🟦️.ts";
import {cloneTreeV1,stageCloneIndexV1,stageCloneStraysV1,stageCloneWholeV1} from "../🟦️.ts";
import {stageSyncPaceV1} from "../../🔁️change-sync/🟦️.ts";
import {liveTree,ports,put,request,stageFolder,still} from "../../🎰️pool/🧪️tests/🎬️scene.ts";

const scratch=(body:(directory:string)=>Promise<void>)=>async()=>{const directory=realpathSync(mkdtempSync(join(tmpdir(),"stage-clone-")));try{await body(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const mac=test.if(process.platform==="darwin");
const index=(live:string)=>{for(const args of [["init","-q"],["add","-A"]])expect(spawnSync("git",["-C",live,...args]).status).toBe(0);};

test("a folder is cloned whole only when no place to go around lies at or below it",()=>{
 const whole=stageCloneWholeV1(["a/b/node_modules"]);
 expect(["a","a/b","a/b/node_modules","a/c","a/b/src"].map(whole)).toEqual([false,false,false,true,true]);
});

mac("the clone keeps file modification times, modes and links as they are, and refuses an existing target",scratch(async directory=>{
 const source=join(directory,"source"),target=join(directory,"target");
 put(source,"deep/run.sh","x\n");chmodSync(join(source,"deep/run.sh"),0o755);utimesSync(join(source,"deep/run.sh"),new Date(1e9),new Date(1e9));
 symlinkSync(join(directory,"live"),join(source,"absolute"));symlinkSync("deep/run.sh",join(source,"relative"));
 expect(await cloneTreeV1(source,target,undefined,{})).toBe(true);
 expect([statSync(join(target,"deep/run.sh")).mode&0o777,statSync(join(target,"deep/run.sh")).mtimeMs]).toEqual([0o755,1e9]);
 expect([readlinkSync(join(target,"absolute")),readlinkSync(join(target,"relative"))]).toEqual([join(directory,"live"),"deep/run.sh"]);
 expect(await cloneTreeV1(source,target,undefined,{})).toBe(false);
 expect(await cloneTreeV1(join(directory,"none"),join(directory,"other"),undefined,{})).toBe(false);
}));

mac("the first build clones around ignored places, which end as in a walked build",scratch(async directory=>{
 const live=liveTree(directory);
 put(live,".gitignore","node_modules/\ncache/\n");put(live,"✏️s/p/package.json","{}\n");put(live,"✏️s/p/node_modules/dep/i.js","i\n");put(live,"✏️s/p/cache/c","c\n");put(live,"✏️s/p/src/a.ts","a\n");index(live);
 const lines:string[]=[];
 await withStageOverlayV1(request(live,stageFolder(directory,"stage",live),line=>lines.push(line)),ports(directory,1,{journal:still as never}),async overlay=>{
  expect(lstatSync(join(overlay,"✏️s/p/node_modules")).isSymbolicLink()).toBe(true);
  expect(readFileSync(join(overlay,"✏️s/p/src/a.ts"),"utf8")).toBe("a\n");
  expect(readdirSync(join(overlay,".🧬semio/🌐hub"))).toEqual([]);
  for(const path of ["✏️s/dir/inner.txt","✏️s/p/src/a.ts"])expect([statSync(join(overlay,path)).mode,Math.round(statSync(join(overlay,path)).mtimeMs)]).toEqual([statSync(join(live,path)).mode,Math.round(statSync(join(live,path)).mtimeMs)]);
 });
 expect(lines.some(line=>line.includes("first build proven"))).toBe(true);
}));

test("a host without the clone builds by walking, with the same result",scratch(async directory=>{
 const live=liveTree(directory);index(live);
 await withStageOverlayV1(request(live,stageFolder(directory,"stage",live)),ports(directory,1,{cloneTree:()=>false}),async overlay=>{expect(readFileSync(join(overlay,"✏️s/dir/inner.txt"),"utf8")).toBe("inner\n");});
}));

test("a folder git does not list in time is walked, and copied stray folders are counted",scratch(async directory=>{
 const root=join(directory,"live");
 put(root,"✏️s/a/x.ts","x\n");put(root,"✏️s/a/🗑️generated/out","o\n");put(root,".🧬semio/b.md","b\n");
 const index=await stageCloneIndexV1(root,["✏️s",".🧬semio"],["node_modules"],[],undefined,async(_root,args)=>args.length===0?["✏️s/a/x.ts",".🧬semio/b.md"]:args.at(-1)==="✏️s"?undefined:[]);
 expect(index?.walked).toEqual(["✏️s"]);
 expect(await stageCloneStraysV1(root,index!.tracked,["✏️s"],()=>false,stageSyncPaceV1(),()=>new Error("cancelled"))).toEqual(["✏️s/a/🗑️generated"]);
}));
