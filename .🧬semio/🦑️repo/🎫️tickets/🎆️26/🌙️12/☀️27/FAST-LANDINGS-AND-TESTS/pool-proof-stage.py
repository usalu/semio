"""🪞️ Builds pool-proof-stage: the two proofs of a stage overlay read the live tree by descriptor, because `repo` runs from a sealed image that answers readFileSync of its own files with captured bytes. Usage: python3 -I pool-proof-stage.py"""
import hashlib,json,os
R='/Users/ueli/Documents/semio/';S=os.path.expanduser('~/.local/share/semio/pool-proof-stage/');B='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/'
sha=lambda b:hashlib.sha256(b).hexdigest();bases={}
def put(p,new,old):
    for d in ('tree/'+os.path.dirname(p),'base'): os.makedirs(S+d,exist_ok=True)
    open(S+'tree/'+p,'wb').write(new)
    if old is not None: open(S+'base/'+sha(old),'wb').write(old)
    bases[p]=None if old is None else sha(old)
OLD='const digest=(path:string):string=>createHash("sha256").update(readFileSync(path)).digest("hex");';NEW=OLD.replace('readFileSync(path)','landLiveBytesV1(path)')
for name,anchor in (('🐑️clone','import {stageBreatheV1,type StageSyncPaceV1}'),('🧽️residue','import {stageBreatheV1,stageSyncTreeV1,')):
    p=B+name+'/🟦️.ts';o=open(R+p,encoding='utf8').read();t=o
    for a,b in ((OLD,NEW),('readFileSync,',''),(anchor,'import {landLiveBytesV1} from "../../📖️live-read/🟦️.ts";\n'+anchor)):
        assert t.count(a)==1,(name,a,t.count(a));t=t.replace(a,b)
    assert 'readFileSync' not in t;put(p,t.encode(),o.encode())
TEST='''/** 🪞️ Contract: `repo` runs from a sealed image whose loader answers `readFileSync` of its own files with the captured bytes; the proofs of a stage overlay judge the live tree as it is now, so a library file that changed after the image was captured neither fails an equal overlay nor passes a stale one.
 * @see ../../🟦️.ts
 * @see ../../../🐑️clone/🟦️.ts */
import {expect,mock,test} from "bun:test";
import * as fs from "node:fs";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";

const real={...fs},originalRead=fs.readFileSync,captured=new Map<string,string>();
mock.module("node:fs",()=>({...real,default:{...real},readFileSync:(name:unknown,options?:BufferEncoding|{encoding?:BufferEncoding})=>{
 const bytes=captured.get(String(name));
 if(bytes===undefined)return originalRead(name as string,options as BufferEncoding);
 return options===undefined?Buffer.from(bytes):bytes;
}}));
const {stageProofV1}=await import("../../🟦️.ts"),{stageCloneProofV1}=await import("../../../🐑️clone/🟦️.ts"),{stageSyncPaceV1}=await import("../../../🔁️change-sync/🟦️.ts");
const path="lib/a.ts",fail=()=>new Error("cancelled");

for(const row of [{name:"an equal overlay",image:"old!",held:"live",differing:[] as string[]},{name:"a stale overlay",image:"old!",held:"old!",differing:[path]}])test(`${row.name} is judged by the live bytes, not by those of the image`,async()=>{
 const directory=realpathSync(mkdtempSync(join(tmpdir(),"stage-proof-"))),root=join(directory,"live"),overlay=join(directory,"overlay");
 try{
  for(const [folder,text] of [[root,"live"],[overlay,row.held]] as const){mkdirSync(dirname(join(folder,path)),{recursive:true});writeFileSync(join(folder,path),text);}
  captured.set(join(root,path),row.image);
  expect(fs.readFileSync(join(root,path),"utf8")).toBe(row.image);
  expect(spawnSync("cmp",["-s",join(root,path),join(overlay,path)]).status).toBe(row.differing.length);
  const since=Number.POSITIVE_INFINITY,pace=stageSyncPaceV1(),no=()=>false;
  expect(await stageProofV1({root,overlay,linked:no,real:no,mirrored:()=>true,skipped:no,omitted:no,pace,fail},[path],since)).toEqual(row.differing);
  expect(await stageCloneProofV1(root,overlay,[path],[path],no,since,pace,fail)).toEqual(row.differing);
 }finally{captured.clear();rmSync(directory,{recursive:true,force:true});}
});
'''
put(B+'🧽️residue/🧪️tests/🪞️sealed-read/🟦️.ts',TEST.encode(),None)
json.dump({"version":1,"id":"pool-proof-stage","lane":"agent","title":"The proofs of a stage overlay read the live tree as it is now, not as the sealed image captured it","after":[],"bases":dict(sorted(bases.items())),"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2)
print('written',list(x[len(B):] for x in bases))
