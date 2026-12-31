#!/usr/bin/env python3
"""🧩️ Writes the candidates beside the present texts: `stage-types-7.ts.new` and `judged.py.new`. Run again after either original changed; every replacement must find its place exactly once."""
import os
H=os.path.dirname(os.path.abspath(__file__));F=H+"/../FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/"
def candidate(source,pairs):
    t=open(source,encoding="utf8").read()
    for a,b in pairs:
        assert t.count(a)==1,(source,a);t=t.replace(a,b)
    open(source+".new","w",encoding="utf8").write(t)
candidate(F+"stage-types-7.ts",[
('import {join} from "node:path";','import {basename,join} from "node:path";'),
("line numbers are shown, not compared.\n","line numbers are shown, not compared. With `TYPES7_KEEP=yes` the compiler's build records of each part and side are kept in `types7-state` beside the stage mirror, so that a call judges again only what changed since any earlier run, also one that was cut off; Without it every call starts empty and the list is cut by position. With records kept the list is cut by path (`types7-kept.ts`), and each part names its files in a line `held by part N`.\n"),
('import {existsSync,mkdtempSync,readFileSync,rmSync} from "node:fs";','import {existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync} from "node:fs";'),
('import {loadedFiles,noVerdict,sameText,type Loaded} from "./types7-loaded.ts";','import {loadedFiles,noVerdict,sameText,type Loaded} from "./types7-loaded.ts";\nimport {keptCompile,parts,prune} from "../FAST-LANDINGS-AND-TESTS/types7-kept.ts";'),
('async function check(root:string,part:readonly string[]):Promise<readonly Row[]>{\n const cache=mkdtempSync(join(tmpdir(),"types7-"));','const alive=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch{return false;}};\nconst store=process.env.TYPES7_KEEP!=="yes"?undefined:process.env.TYPES7_STATE??join(mirror,"..","types7-state");\nif(store!==undefined){mkdirSync(store,{recursive:true});for(const entry of readdirSync(store)){const owner=/^work-(\\d+)-/u.exec(entry);if(owner&&!alive(Number(owner[1])))rmSync(join(store,entry),{recursive:true,force:true});}}\nasync function check(root:string,name:string,part:readonly string[]):Promise<readonly Row[]>{\n const keep=store!==undefined&&(root===mirror||root===here)?(root===mirror?"stage-"+basename(mirror):"live"):undefined,cache=mkdtempSync(keep===undefined?join(tmpdir(),"types7-"):join(store!,"work-"+process.pid+"-"));\n const compile=(request:object)=>side.typecheckCompileV1({...request,capacity:booked});'),
('compile:(request:object)=>side.typecheckCompileV1({...request,capacity:booked})});\n  if(!(result','compile:keep===undefined?compile:(request:{configuration:string})=>keptCompile(store!,keep,name,request,compile)});\n  if(!(result'),
(' for(let from=0;from<files.length;from+=per){\n  const part=files.slice(from,from+per),known=',' const cut=store===undefined?Array.from({length:Math.ceil(files.length/per)},(_,at)=>({name:"",files:files.slice(at*per,(at+1)*per)})):parts(files,per);\n for(const [at,{name,files:part}] of cut.entries()){\n  if(store!==undefined)console.log(`held by part ${at+1}: ${JSON.stringify(part)}`);\n  const known='),
('await check(live,known),after=await check(mirror,part)','await check(live,name,known),after=await check(mirror,name,part)'),
('part ${from/per+1} of ${Math.ceil(files.length/per)}:','part ${at+1} of ${cut.length}:'),
('  {const read=reads.at(-1)!,','  if(store!==undefined)prune(store);\n  {const read=reads.at(-1)!,'),
('console.log(`read in part ${from/per+1}:','console.log(`read in part ${at+1}:'),
])
candidate(H+"/judged.py",[
("where={f:i//PER+1 for i,f in enumerate(files)};worst=0\n","held=re.findall(r\"^held by part (\\d+): (.*)$\",log,re.M);total=re.search(r\"^part \\d+ of (\\d+):\",log,re.M);where={f:int(n) for n,row in held for f in json.loads(row)} if held else {f:i//PER+1 for i,f in enumerate(files)};worst=0;total=total[1] if total else (\"?\" if held else -(-len(files)//PER))\n"),
("import os,re,sys\n","import json,os,re,sys\n"),
('print(f"{len(done)} of {-(-len(files)//PER)} parts count,','print(f"{len(done)} of {total} parts count,'),
])
