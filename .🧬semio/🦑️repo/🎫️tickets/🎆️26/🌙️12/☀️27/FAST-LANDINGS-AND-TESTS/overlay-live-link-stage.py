"""🔗️ Builds `stage-run-names-old-text-stage` (part 1 only): a law on a built overlay that no link below its roots and no package of its own leads to a source file of live. Usage: python3 -I overlay-live-link-stage.py"""
import json,os,shutil
R='/Users/ueli/Documents/semio/';S='/Users/ueli/.local/share/semio/stage-run-names-old-text-stage/'
L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🪟️overlay/🧪️tests/🔒️no-live-source/'
shutil.rmtree(S,ignore_errors=True);os.makedirs(S+'base');bases={}
def new(path,text):
    assert not os.path.exists(R+path),path;bases[path]=None;os.makedirs(os.path.dirname(S+'tree/'+path),exist_ok=True);open(S+'tree/'+path,'w',encoding='utf8').write(text)
new(L+'🐍️.py','''"""🐍️ The independent walk of a built overlay: every link that leads to a source file of the live checkout, outside its caches and the packages of others."""
import json,os,sys
live,overlay=(os.path.realpath(path) for path in sys.argv[1:3])
leaks=[]
for folder,folders,files in os.walk(overlay,followlinks=False):
    for name in folders+files:
        path=os.path.join(folder,name)
        if not os.path.islink(path):
            continue
        parts=os.path.relpath(os.path.realpath(path),live).split(os.sep)
        if parts[0]!=".." and parts[0] not in (".cache",".nx",".\\U0001f9ecsemio") and "node_modules" not in parts:
            leaks.append(os.path.relpath(path,overlay).replace(os.sep,"/"))
json.dump(sorted(leaks),sys.stdout,ensure_ascii=False)
''')
new(L+'🟦️.ts','''/** 🔗️ Law: in a built overlay no link below its roots, and no package of our own in a `node_modules`, leads to a source file of the live checkout: a test run in the copy reads the text of the stage. */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,isAbsolute,join,relative,sep} from "node:path";
import {requireTestToolV1} from "../../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {readLandPolicyV1} from "../../../🟦️.ts";
import {landBuildOverlayV1} from "../../🟦️.ts";

const STORES=[".cache",".nx",".🧬semio"];
const put=(path:string,text:string):void=>{mkdirSync(dirname(path),{recursive:true});writeFileSync(path,text);};
const link=(target:string,path:string):void=>{mkdirSync(dirname(path),{recursive:true});symlinkSync(target,path,"junction");};
const leaks=(live:string,overlay:string):string[]=>{
 const found:string[]=[],walk=(directory:string):void=>{
  for(const entry of readdirSync(directory,{withFileTypes:true})){
   const path=join(directory,entry.name);
   if(entry.isDirectory()){walk(path);continue;}
   if(!entry.isSymbolicLink()||!existsSync(path))continue;
   const inside=relative(live,realpathSync(path)),parts=inside.split(sep);
   if(parts[0]!==".."&&!isAbsolute(inside)&&!STORES.includes(parts[0]!)&&!parts.includes("node_modules"))found.push(relative(overlay,path).split(sep).join("/"));
  }
 };
 walk(overlay);return found.sort();
};
const theirs=(live:string,overlay:string):string[]=>{const run=spawnSync(requireTestToolV1("python"),["-I",join(import.meta.dir,"🐍️.py"),live,overlay],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout) as string[];};

test("no link of a built overlay leads to a source file of live, neither below its roots nor among our own packages",async()=>{
 const directory=realpathSync(mkdtempSync(join(tmpdir(),"semio-no-live-source-")));
 try{
  const live=join(directory,"live"),overlay=join(directory,"base","pool-0"),library=join(live,"🧰️framework/a"),limits=readLandPolicyV1();
  put(join(live,"package.json"),JSON.stringify({name:"root",workspaces:["🧰️framework/a","🌎️hub/app"]}));
  put(join(library,"package.json"),'{"name":"@semio-tech/a","version":"0.0.0","exports":"./src/index.ts"}');put(join(library,"src/index.ts"),"export const a=1;\\n");
  put(join(live,"🌎️hub/app/package.json"),'{"name":"@semio-tech/app","version":"0.0.0","dependencies":{"@semio-tech/a":"workspace:*","other":"1.0.0"}}');put(join(live,"🌎️hub/app/index.ts"),"export{a}from\\"@semio-tech/a\\";\\n");
  put(join(live,".cache/store/other/index.js"),"module.exports=1;\\n");
  link(library,join(live,"node_modules/@semio-tech/a"));link(join(live,".cache/store/other"),join(live,"node_modules/other"));link(library,join(live,"🌎️hub/app/node_modules/@semio-tech/a"));
  const policy={...limits,overlay:{...limits.overlay,retain:false,inputs:[],mirrors:{}}} as unknown as typeof limits;
  await landBuildOverlayV1(live,overlay,{entries:[],bytes:new Map()} as never,{},policy);
  for(const path of ["node_modules/@semio-tech/a","🌎️hub/app/node_modules/@semio-tech/a"])expect(realpathSync(join(overlay,path)),path).toBe(realpathSync(join(overlay,"🧰️framework/a")));
  expect(leaks(live,overlay)).toEqual([]);expect(theirs(live,overlay)).toEqual([]);
  link(join(library,"src/index.ts"),join(overlay,"🧰️framework/planted.ts"));
  expect(leaks(live,overlay)).toEqual(["🧰️framework/planted.ts"]);expect(theirs(live,overlay)).toEqual(["🧰️framework/planted.ts"]);
 }finally{rmSync(directory,{recursive:true,force:true});}
},120_000);
''')
json.dump({"version":1,"id":"stage-run-names-old-text-stage","lane":"agent","title":"No link of a built overlay leads to a source file of live","after":[],"bases":bases,"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2)
print(len(bases),'files')
