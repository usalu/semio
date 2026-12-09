/** 🧪️ Tests for the bounded cache tree walk: sizes, entries and recency equal an independent Python census, progress carries real counts in a label the progress channel accepts, a fresh file ends a walk that only asks whether a unit is recent, and cancellation stops it. */
import {spawnSync} from "node:child_process";
import {linkSync,mkdirSync,mkdtempSync,rmSync,symlinkSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {afterAll,expect,test} from "bun:test";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {cacheRunnerPortsV1,measureCacheTreeV1} from "../../🏃️runner/🟦️.ts";
import tree from "./🧫️tree.json" with {type:"json"};

const root=mkdtempSync(join(tmpdir(),"cache-walk-")),labelPattern=/^[A-Za-z0-9:_/.-]+$/u,old=new Date(Date.now()-10*86_400_000);
afterAll(()=>rmSync(root,{recursive:true,force:true}));

const ports=(labels:string[]=[],controller=new AbortController())=>cacheRunnerPortsV1({signal:controller.signal,progress:async stage=>{labels.push(stage);},exclusive:async()=>({release(){}}),now:()=>Date.now()});

function build(name:string):string{
 const base=join(root,name);
 for(let directory=0;directory<tree.directories;directory++)for(let file=0;file<tree.filesPerDirectory;file++){
  const path=join(base,"d"+directory,"sub"+(file%tree.subdirectories),"f"+file+(file%tree.sqliteEvery===0?".sqlite":".bin"));
  mkdirSync(join(path,".."),{recursive:true});writeFileSync(path,Buffer.alloc(tree.bytes[file%tree.bytes.length]!,file));utimesSync(path,old,old);
 }
 linkSync(join(base,"d0","sub0","f0.sqlite"),join(base,"hardlink.sqlite"));symlinkSync(join(base,"d0"),join(base,"link"));
 return base;
}

function census(base:string):{bytes:number;files:number}{
 const run=spawnSync(testPythonV1()??"python3",["-I","-c",`
import json,os,sys
seen=set();bytes=0;files=0
for d,_,fs in os.walk(sys.argv[1]):
  for f in fs:
    s=os.lstat(os.path.join(d,f))
    if os.path.islink(os.path.join(d,f)):continue
    if s.st_nlink>1:
      if (s.st_dev,s.st_ino) in seen:continue
      seen.add((s.st_dev,s.st_ino))
    bytes+=s.st_blocks*512;files+=1
print(json.dumps({"bytes":bytes,"files":files}))`,base],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 return JSON.parse(run.stdout);
}

test("the walk counts what an independent census counts and reports counts in an accepted label",async()=>{
 const base=build("census"),labels:string[]=[],measure=await measureCacheTreeV1(base,ports(labels),5_000_000,"unit/census");
 const expected=census(base);
 expect(measure.partial).toBe(false);expect(measure.bytes).toBe(expected.bytes);
 expect(measure.entries).toBeGreaterThanOrEqual(expected.files);
 expect(measure.sqlite.length).toBeGreaterThan(0);
 expect(labels.length).toBeGreaterThan(0);
 for(const label of labels){expect(label).toMatch(labelPattern);expect(label).toMatch(/^unit\/census-\d+-entries-\d+-MiB$/u);}
});

test("a fresh file ends a walk that only asks whether the unit is recent, an old tree is walked whole, and the entry limit marks the answer partial",async()=>{
 const base=build("recent"),whole=await measureCacheTreeV1(base,ports(),5_000_000,"unit/recent",7*86_400_000);
 expect(whole.partial).toBe(false);
 const fresh=join(base,"d1","fresh.bin");writeFileSync(fresh,"x");
 const early=await measureCacheTreeV1(base,ports(),5_000_000,"unit/recent",60_000);
 expect(early.partial).toBe(true);expect(early.entries).toBeLessThan(whole.entries);expect(Date.now()-early.recencyMs).toBeLessThan(60_000);
 const bounded=await measureCacheTreeV1(base,ports(),10,"unit/recent");
 expect(bounded.partial).toBe(true);expect(bounded.entries).toBe(11);
});

test("a cancelled walk throws instead of finishing",async()=>{
 const base=build("cancel"),controller=new AbortController();controller.abort();
 await expect(measureCacheTreeV1(base,ports([],controller),5_000_000,"unit/cancel")).rejects.toThrow();
});
