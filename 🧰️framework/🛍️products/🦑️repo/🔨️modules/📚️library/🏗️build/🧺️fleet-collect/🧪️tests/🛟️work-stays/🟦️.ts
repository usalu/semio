/** 🛟️ Law: lost, recovered, conflicting, held and set-aside work is removed by no form of `repo cache gc` and by no class that touches loose files, however old, however named and however short the disk; the rubbish beside it goes, so the collectors really ran. On an invented checkout and home only.
 * @see ../../../../⚡️caching/💾️storage/🧾️ledger/🛟️work/🔣️.json, ./🔣️.json, ./🐍️.py */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {cpSync,existsSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {basename,dirname,join} from "node:path";
import {requirePinnedTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {cacheLedgerV1} from "../../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import {requireNoWorkV1,workAreaRefusalV1,workAtV1} from "../../../../⚡️caching/💾️storage/🧾️ledger/🛟️work/🟦️.ts";
import work from "../../../../⚡️caching/💾️storage/🧾️ledger/🛟️work/🔣️.json" with {type:"json"};
import {landOverlayBaseV1} from "../../../🚉️land/🏠️overlay-base/🟦️.ts";
import {cacheArgumentsV1} from "../../../🧹️cache-gc/⌨️command/🟦️.ts";
import {meshPolicyV1} from "../../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs";
import corpus from "./🔣️.json" with {type:"json"};

const boxes:string[]=[],DAY=86_400_000;afterAll(()=>{for(const box of boxes)rmSync(box,{recursive:true,force:true});});

function world(){
 const box=realpathSync(mkdtempSync(join(tmpdir(),"work-stays-"))),home=join(box,"home"),root=join(box,"checkout");boxes.push(box);
 mkdirSync(home);mkdirSync(join(root,"tmp"),{recursive:true});
 const base=basename(landOverlayBaseV1(root,{HOME:home},home)),place=(row:{at:string;path:string})=>join(row.at==="home"?home:root,row.path.replace("BASE",base)),put=(path:string,text:string)=>{mkdirSync(dirname(path),{recursive:true});writeFileSync(path,text);};
 const age=(path:string,days:number)=>{const at=(Date.now()-days*DAY)/1000;for(let step=path;step!==home&&step!==root&&step!==dirname(step);step=dirname(step))utimesSync(step,at,at);};
 put(join(root,...meshPolicyV1.disk.cacheLedger),"");cpSync(join(import.meta.dir,"../../../../⚡️caching/💾️storage/🧾️ledger/🔣️policy.json"),join(root,...meshPolicyV1.disk.cacheLedger));put(join(root,".cache/f/machine.json"),"{}");
 const kept=corpus.work.map((row,index)=>({path:place(row),text:"only copy of "+row.path,days:corpus.ageDaysTurn[index%corpus.ageDaysTurn.length]!})),rubbish=corpus.rubbish.map(row=>({name:row.class,path:place(row),file:row.file===null?place(row):join(place(row),row.file)}));
 for(const row of kept)put(row.path,row.text);
 for(const row of rubbish)put(row.file,"x".repeat(4096));
 for(const row of corpus.youngBeside)put(place(row),"x");
 for(const row of [...kept,...rubbish.map(item=>({path:item.file,days:400}))])age(row.path,row.days);
 const run=(what:string)=>spawnSync(process.execPath,[join(import.meta.dir,"🧒️collect.ts"),root,home,what],{cwd:root,env:{...process.env,HOME:home,TMPDIR:join(root,"tmp")},encoding:"utf8",timeout:100_000});
 return{run,missing:()=>kept.filter(row=>!existsSync(row.path)||readFileSync(row.path,"utf8")!==row.text).map(row=>row.path.slice(box.length+1)),left:(name:string)=>rubbish.filter(row=>row.name===name&&existsSync(row.path)).map(row=>row.path.slice(box.length+1))};
}

for(const form of corpus.forms)test("repo cache "+form.join(" ")+" leaves the work and takes what is due",()=>{
 const box=world(),run=box.run(JSON.stringify(form));
 expect(box.missing(),run.stdout.slice(-1500)+run.stderr.slice(-1500)).toEqual([]);
 expect(run.status,run.stdout.slice(-1500)+run.stderr.slice(-1500)).toBe(0);
 if(!form.some(word=>word.startsWith("--within")))expect(box.left("bounds")).toEqual([]);
},120_000);

for(const name of ["overlays","worktree-cache","build-outputs","leaked-images"])test("the class "+name+" leaves the work",()=>{
 const box=world(),run=box.run(name);
 expect(run.status,run.stderr.slice(-1500)).toBe(0);
 expect(box.missing()).toEqual([]);
 expect(box.left(name)).toEqual([]);
},120_000);

test("how a path meets a folder of work equals the fixture and the Python reading",()=>{
 const expected=corpus.paths.map(row=>row.answer);
 expect(corpus.paths.map(row=>workAtV1(row.path)??null)).toEqual(expected as never);
 const run=spawnSync(requirePinnedTestToolV1("python"),["-I",join(import.meta.dir,"🐍️.py")],{input:JSON.stringify({root:work.root,places:work.places,paths:corpus.paths.map(row=>row.path)}),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);expect(JSON.parse(run.stdout)).toEqual(expected);
 for(const row of corpus.paths)if(row.answer===null)requireNoWorkV1(row.path);else expect(()=>requireNoWorkV1(row.path)).toThrow(" / ");
});

test("its names are refused as an area in English and German, and no area of the ledger collects it",()=>{
 for(const name of corpus.refusedNames)for(const option of ["--area","--except"]){expect(()=>cacheArgumentsV1(["gc",`${option}=${name}`])).toThrow("never collected");expect(workAreaRefusalV1(name)).toContain("nie gesammelt");}
 for(const area of cacheLedgerV1().areas){if("collect" in area&&area.collect!==undefined&&area.root==="native"&&typeof area.directory==="string")expect(workAtV1("/x/.cache/"+area.directory),area.id).toBeUndefined();expect(workAreaRefusalV1(area.id),area.id).toBeUndefined();}
});
