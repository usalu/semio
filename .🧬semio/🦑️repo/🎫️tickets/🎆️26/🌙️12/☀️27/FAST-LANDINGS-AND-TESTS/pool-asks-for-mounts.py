"""🏗️ Builds `pool-asks-for-mounts-stage` from the live texts: no overlay is renamed to trash while a volume is mounted inside it, and the sweep names trash a mount keeps. Usage: python3 -I pool-asks-for-mounts.py"""
import os as _os;_os.environ['SEMIO_REPO_SELF_REINSTALL']='off'  # a direct call of repo may start its own reinstall on the hub (29 December)
import hashlib,json,os,shutil,sys
LIVE='/Users/ueli/Documents/semio/'
STAGE=os.path.expanduser('~/.local/share/semio/pool-asks-for-mounts-stage')
B='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/'
texts,bases={},{}

def load(path):
    if path not in texts:
        data=open(LIVE+B+path,'rb').read();bases[B+path]=hashlib.sha256(data).hexdigest();texts[path]=data.decode()
    return texts[path]
def sub(path,old,new,count=1):
    text=load(path);found=text.count(old)
    if found!=count:sys.exit('%s: %r found %d times, wanted %d'%(path,old[:90],found,count))
    texts[path]=text.replace(old,new)
def add(path,text):
    if os.path.exists(LIVE+B+path):sys.exit(path+' exists')
    bases[B+path]=None;texts[path]=text

I='🚉️land/🎭️stage-run/💿️images/🟦️.ts'
sub(I,'import {existsSync,realpathSync} from "node:fs";\n','import {existsSync,realpathSync} from "node:fs";\nimport {stageRunTextV1} from "../📖️texts/🟦️.ts";\n')
sub(I,'/** 🧟️ After a test was ended','''/** 🚏️ The question before an overlay is renamed: releases what may be released and, when a volume stays mounted inside, says which in one line in both languages; whether the overlay is to be left as it is. After a rename nobody could ask, because the system knows an image by its old path. */
export function stageImagesStayV1(overlay:string,say:(line:string)=>void=line=>{process.stderr.write(line+"\\n");},ports:StageImagesPortsV1={}):boolean{
 const held=stageImagesHeldV1(overlay,ports);
 if(held.length)say((["en","de"] as const).map(language=>stageRunTextV1(language,"overlay.mounted",{overlay,path:held.join(", ")})).join(" / "));
 return held.length>0;
}

/** 🧟️ After a test was ended''')

X='🚉️land/🎭️stage-run/📖️texts/🔣️.json'
sub(X,'    "overlay.too-long": {','''    "overlay.mounted": {
      "en": "{overlay} keeps a mounted volume ({path}); it is neither renamed nor cleaned",
      "de": "{overlay} behält ein eingehängtes Volume ({path}); es wird weder umbenannt noch geleert"
    },
    "overlay.too-long": {''')

P='🚉️land/🎭️stage-run/🎰️pool/🟦️.ts'
sub(P,'export function stagePoolSetAsideV1(overlay:string,realSuffix:string,policy:StagePoolPolicyV1=STAGE_POOL_POLICY_V1):string|undefined{\n','export function stagePoolSetAsideV1(overlay:string,realSuffix:string,policy:StagePoolPolicyV1=STAGE_POOL_POLICY_V1,ports:Readonly<{images?:StageImagesPortsV1;say?:(line:string)=>void}>={}):string|undefined{\n if(stageImagesStayV1(overlay,ports.say,ports.images))return undefined;\n')
sub(P,'import schema from "./🧬️schema/🔣️.json" with {type:"json"};\n','import schema from "./🧬️schema/🔣️.json" with {type:"json"};\nimport {stageImagesStayV1,type StageImagesPortsV1} from "../💿️images/🟦️.ts";\n')

S='🚉️land/🪟️overlay/🎰️slots/🟦️.ts'
sub(S,'export type LandOverlayRetireRefusalV1="missing"|"in-use"|"queued"|"last-finished"|"last-used"|"declined";','export type LandOverlayRetireRefusalV1="missing"|"in-use"|"queued"|"last-finished"|"last-used"|"declined"|"mounted";')
sub(S,'it was used most recently, or the caller said no. */','it was used most recently, the caller said no, or a volume is mounted inside it. */')
sub(S,'rename?:(from:string,to:string)=>void;looked?:()=>Promise<void>}>;','rename?:(from:string,to:string)=>void;looked?:()=>Promise<void>;images?:StageImagesPortsV1;say?:(line:string)=>void}>;')
sub(S,'  if(!await confirm(overlay))return refused("declined");\n','  if(!await confirm(overlay))return refused("declined");\n  if(stageImagesStayV1(overlay,ports.say,ports.images))return refused("mounted");\n')
load(S);at=texts[S].index('\nimport ')+1
texts[S]=texts[S][:at]+'import {stageImagesStayV1,type StageImagesPortsV1} from "../../🎭️stage-run/💿️images/🟦️.ts";\n'+texts[S][at:]

R='🚉️land/🪟️overlay/🔄️refresh/🟦️.ts'
sub(R,'export function landSetRootsAsideV1(root:string,overlay:string):string|undefined{\n','export function landSetRootsAsideV1(root:string,overlay:string,say?:(line:string)=>void,images?:StageImagesPortsV1):string|undefined{\n if(stageImagesStayV1(overlay,say,images))return undefined;\n')
sub(R,'const aside=landSetRootsAsideV1(root,overlay);','const aside=landSetRootsAsideV1(root,overlay,refresh.notice);')
load(R);at=texts[R].index('\nimport ')+1
texts[R]=texts[R][:at]+'import {stageImagesStayV1,type StageImagesPortsV1} from "../../🎭️stage-run/💿️images/🟦️.ts";\n'+texts[R][at:]

W='🧹️cache-gc/🪣️stage-sweep/🟦️.ts'
sub(W,'progress?:(name:string)=>void|Promise<void>;busy?:()=>boolean;lockRoot?:string}>;','progress?:(name:string)=>void|Promise<void>;busy?:()=>boolean;lockRoot?:string;mounts?:()=>readonly string[]|Promise<readonly string[]>}>;')
sub(W,''' for(const base of request.bases){
  if(request.dryRun){for(const name of stageTrashV1(base))request.write(join(base,name));continue;}
  if(!stageTrashV1(base).length)continue;
''',''' let mounts:readonly string[]|undefined;
 for(const base of request.bases){
  const found=stageTrashV1(base);
  if(!found.length)continue;
  mounts??=await Promise.resolve((request.mounts??cacheMountPointsV1)()).catch(()=>[]);
  const kept=stageTrashMountedV1(base,found,mounts),free=():readonly string[]=>stageTrashV1(base).filter(name=>!kept.has(name));
  for(const[name,point]of kept)request.write((["en","de"] as const).map(language=>stageSweepTextV1(language,"trash-mounted",{name:join(base,name),path:point})).join(" / "));
  if(request.dryRun){for(const name of free())request.write(join(base,name));continue;}
  if(!free().length)continue;
''')
sub(W,'   for(const name of stageTrashV1(base)){\n    request.signal?.throwIfAborted();','   for(const name of free()){\n    request.signal?.throwIfAborted();')
sub(W,'/** 🧹️ Removes trash, and nothing but trash,','''/** 🧲️ Which trash of one base a mounted volume keeps: per name the first mount point at or below it, under the given or the physical spelling of the base. */
export function stageTrashMountedV1(base:string,names:readonly string[],mounts:readonly string[]):ReadonlyMap<string,string>{
 let real=base;try{real=realpathSync(base);}catch{}
 return new Map(names.flatMap(name=>{const paths=[join(base,name),join(real,name)],point=mounts.find(mount=>paths.some(path=>mount===path||mount.startsWith(path+sep)));return point===undefined?[]:[[name,point] as const];}));
}

/** 🧹️ Removes trash, and nothing but trash,''')

Q='🧹️cache-gc/🪣️stage-sweep/🧬️schema/🔣️.json'
sub(Q,'     "why": "The stage overlay is removed; these files exist nowhere else."\n','     "why": "The stage overlay is removed; these files exist nowhere else.",\n     "trash-mounted": "{name} cannot be removed: a volume is mounted inside it ({path})."\n')
sub(Q,'     "why": "Das Stage-Overlay wird entfernt; diese Dateien gibt es sonst nirgends."\n','     "why": "Das Stage-Overlay wird entfernt; diese Dateien gibt es sonst nirgends.",\n     "trash-mounted": "{name} lässt sich nicht entfernen: darin ist ein Volume eingehängt ({path})."\n')

D='🚉️land/🎭️stage-run/💿️images/🧪️tests/'
add(D+'🔣️renames.json',json.dumps({"base":"/h/.l/aaaa","names":["trash-pool-0-aaaaaa","trash-pool-1-bbbbbb","trash-warm-0-cccccc"],"cases":[
 {"id":"no mount","mounts":["/","/Volumes/x"],"kept":{}},
 {"id":"mounted deep inside","mounts":["/h/.l/aaaa/trash-pool-0-aaaaaa/.cache/test-sandbox/a/mount"],"kept":{"trash-pool-0-aaaaaa":"/h/.l/aaaa/trash-pool-0-aaaaaa/.cache/test-sandbox/a/mount"}},
 {"id":"the trash itself is a mount point","mounts":["/h/.l/aaaa/trash-warm-0-cccccc"],"kept":{"trash-warm-0-cccccc":"/h/.l/aaaa/trash-warm-0-cccccc"}},
 {"id":"a name that only begins alike","mounts":["/h/.l/aaaa/trash-pool-1-bbbbbbb/x"],"kept":{}}]},indent=1)+'\n')
add(D+'🐍️renames.py','''"""🔮️ Decides on its own which trash of the vectors a mount keeps, as the oracle of the TypeScript rule."""
import json,posixpath,sys

v=json.load(open(sys.argv[1],encoding='utf8'))
def kept(mounts):
    found={}
    for name in v['names']:
        path=posixpath.join(v['base'],name)
        for mount in mounts:
            if posixpath.commonpath([mount,path])==path:found[name]=mount;break
    return found
print(json.dumps([kept(case['mounts']) for case in v['cases']]))
''')
add(D+'renames.test.ts','''import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,realpathSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import vectors from "./🔣️renames.json" with {type:"json"};
import {stageImagesStayV1} from "../🟦️.ts";
import {stagePoolSetAsideV1} from "../../🎰️pool/🟦️.ts";
import {landOverlayMarkerV1} from "../../../🟦️.ts";
import {landRetireOverlaySlotV1} from "../../../🪟️overlay/🎰️slots/🟦️.ts";
import {landSetRootsAsideV1} from "../../../🪟️overlay/🔄️refresh/🟦️.ts";
import {stageTrashMountedV1,sweepStageTrashV1} from "../../../../🧹️cache-gc/🪣️stage-sweep/🟦️.ts";

const scratch=(run:(directory:string)=>Promise<void>|void)=>async()=>{const directory=realpathSync(mkdtempSync(join(tmpdir(),"stage-mounts-")));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const put=(root:string,file:string,text="x")=>{mkdirSync(join(root,file,".."),{recursive:true});writeFileSync(join(root,file),text);};
const inside=(overlay:string)=>join(overlay,".cache","test-sandbox","a","mount");
const invented=(overlay:string,detached:string[]=[])=>({may:()=>true,list:()=>[{image:"/elsewhere/kept.dmg",target:inside(overlay)}],detach:(mount:string)=>{detached.push(mount);return false;}});
const spoken=()=>{const lines:string[]=[];return {lines,say:(line:string)=>{lines.push(line);}};};
const named=(lines:readonly string[],overlay:string)=>{expect(lines).toHaveLength(1);expect(lines[0]).toContain(inside(overlay));expect(lines[0]).toContain("neither renamed nor cleaned");expect(lines[0]).toContain("weder umbenannt noch geleert");};

test("a mounted volume that stays is named once and its overlay is left as it is",scratch(directory=>{
 const overlay=join(directory,"pool-0"),{lines,say}=spoken(),detached:string[]=[];
 mkdirSync(overlay);
 expect(stageImagesStayV1(overlay,say,invented(overlay,detached))).toBe(true);
 expect(detached).toEqual([]);
 named(lines,overlay);
}));

test("the pool sets no overlay aside while a volume is mounted in it, and does when none is",scratch(directory=>{
 const overlay=join(directory,"pool-0"),{lines,say}=spoken();
 put(overlay,"a.ts");
 expect(stagePoolSetAsideV1(overlay,".real",undefined,{images:invented(overlay),say})).toBeUndefined();
 expect(readdirSync(directory)).toEqual(["pool-0"]);
 named(lines,overlay);
 expect(stagePoolSetAsideV1(overlay,".real",undefined,{images:{may:()=>true,list:()=>[]},say})).toBeDefined();
 expect(existsSync(overlay)).toBe(false);
}));

test("a landing slot with a mounted volume is not retired",scratch(async base=>{
 for(const [name,used] of [["warm-0",1000],["warm-1",2000]] as const){put(base,name+"/file");put(base,name+"/"+landOverlayMarkerV1);put(base,name+".sync.json","{}");utimesSync(join(base,name+".sync.json"),used,used);}
 const overlay=join(base,"warm-0"),{lines,say}=spoken(),before=readdirSync(base).sort();
 expect(await landRetireOverlaySlotV1(base,"warm-0",()=>true,{images:invented(overlay),say})).toEqual({retired:false,reason:"mounted"});
 expect(readdirSync(base).sort()).toEqual(before);
 named(lines,overlay);
}));

test("the refresh sets no folder of an overlay aside while a volume is mounted in it",scratch(directory=>{
 const root=join(directory,"live"),overlay=join(directory,"warm-0"),{lines,say}=spoken();
 put(root,"lib/a.ts");put(overlay,"lib/a.ts");
 expect(landSetRootsAsideV1(root,overlay,say,invented(overlay))).toBeUndefined();
 expect(readdirSync(overlay)).toEqual(["lib"]);
 expect(readdirSync(directory).filter(name=>name.startsWith("trash-"))).toEqual([]);
 named(lines,overlay);
}));

test("which trash a mount keeps matches the vectors and an independent oracle",()=>{
 const kept=vectors.cases.map(row=>Object.fromEntries(stageTrashMountedV1(vectors.base,vectors.names,row.mounts)));
 expect(kept).toEqual(vectors.cases.map(row=>row.kept));
 const result=Bun.spawnSync(["repo","tools","exec","--light","python","--",fileURLToPath(new URL("./🐍️renames.py",import.meta.url)),fileURLToPath(new URL("./🔣️renames.json",import.meta.url))]);
 expect(result.exitCode,result.stderr.toString()).toBe(0);
 expect(JSON.parse(result.stdout.toString())).toEqual(kept);
});

test("the sweep names mounted trash once and removes the rest",scratch(async directory=>{
 const base=join(directory,"base"),held="trash-pool-0-aaaaaa",free="trash-pool-1-bbbbbb",lines:string[]=[];
 put(base,held+"/x");put(base,free+"/x");
 const mount=join(base,held,".cache","mount");
 expect(await sweepStageTrashV1({bases:[base],dryRun:false,lockRoot:join(directory,"locks"),busy:()=>false,mounts:()=>[mount],write:line=>{lines.push(line);}})).toBe(1);
 expect(readdirSync(base)).toEqual([held]);
 const said=lines.filter(line=>line.includes("cannot be removed"));
 expect(said).toHaveLength(1);
 expect(said[0]).toContain(mount);expect(said[0]).toContain("lässt sich nicht entfernen");
}));
''')

shutil.rmtree(STAGE,ignore_errors=True)
for path,text in texts.items():
    target=os.path.join(STAGE,'tree',B+path);os.makedirs(os.path.dirname(target),exist_ok=True);open(target,'w').write(text)
os.makedirs(STAGE+'/base',exist_ok=True)
for path,digest in bases.items():
    if digest:shutil.copyfile(LIVE+path,STAGE+'/base/'+digest)
json.dump({"version":1,"id":"pool-asks-for-mounts-stage","lane":"agent","title":"No overlay becomes trash with a volume mounted inside, and the sweep names trash a mount keeps","after":[],"bases":bases,"deletes":[]},open(STAGE+'/stage.json','w'),ensure_ascii=False,indent=1)
print(len(texts),'files')
