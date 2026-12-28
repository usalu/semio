"""🔗️ Builds pool-link-proof-stage: in a folder of the overlay that is not a full copy (`.cache`), a file that is a link to the live file itself is the live state. Usage: python3 -I pool-link-proof-stage.py"""
import hashlib,json,os
R='/Users/ueli/Documents/semio/';S=os.path.expanduser('~/.local/share/semio/pool-link-proof-stage/');B='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🧽️residue/';assert not os.path.exists(S)
sha=lambda b:hashlib.sha256(b).hexdigest();bases={}
def put(p,new,old):
    for d in ('tree/'+os.path.dirname(p),'base'): os.makedirs(S+d,exist_ok=True)
    open(S+'tree/'+p,'wb').write(new);bases[p]=None if old is None else sha(old)
    if old is not None: open(S+'base/'+sha(old),'wb').write(old)
p=B+'🟦️.ts';o=open(R+p,encoding='utf8').read();t=o
for a,b in (('  }else same=held.isFile()&&held.size===live.size','  }else if(held.isSymbolicLink()&&!judge.mirrored(top))same=readlinkSync(join(overlay,path))===join(root,path);\n  else same=held.isFile()&&held.size===live.size'),('(absence, SHA-256 of the content, link target, member names of a mirrored folder)','(absence, SHA-256 of the content, link target, member names of a mirrored folder; outside the mirrored folders a link to the live file itself is its live state)')):
    assert t.count(a)==1,a;t=t.replace(a,b)
put(p,t.encode(),o.encode())
put(B+'🧪️tests/🔗️linked-file/🟦️.ts','''/** 🔗️ Contract: the overlay holds files of a folder it does not mirror (`.cache`) as links to the live files; after a run replaced such a link by a file of its own and the refresh linked it again, the link is the live state, while a file of its own with other content, a link elsewhere and any link in a mirrored folder still differ.
 * @see ../../🟦️.ts */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {stageProofV1} from "../../🟦️.ts";
import {stageSyncPaceV1} from "../../../🔁️change-sync/🟦️.ts";

const no=()=>false,fail=()=>new Error("cancelled");
for(const row of [
 {name:"a link to the live file outside the mirrored folders",path:".cache/f/state.json",make:(live:string,held:string)=>symlinkSync(live,held),differs:false,same:true},
 {name:"a file of its own with other content",path:".cache/f/state.json",make:(_live:string,held:string)=>writeFileSync(held,"else"),differs:true,same:false},
 {name:"a link to another file",path:".cache/f/state.json",make:(live:string,held:string)=>{writeFileSync(live+".other","else");symlinkSync(live+".other",held);},differs:true,same:false},
 {name:"a link to the live file in a mirrored folder",path:"lib/state.json",make:(live:string,held:string)=>symlinkSync(live,held),differs:true,same:true}
])test(`${row.name} ${row.differs?"differs":"is the live state"}`,async()=>{
 const directory=realpathSync(mkdtempSync(join(tmpdir(),"stage-link-"))),root=join(directory,"live"),overlay=join(directory,"overlay"),live=join(root,row.path),held=join(overlay,row.path);
 try{
  for(const file of [live,held])mkdirSync(dirname(file),{recursive:true});
  writeFileSync(live,"live");row.make(live,held);
  expect(spawnSync("cmp",["-s",live,held]).status===0).toBe(row.same);
  expect(await stageProofV1({root,overlay,linked:no,real:no,mirrored:top=>top==="lib",skipped:no,omitted:no,pace:stageSyncPaceV1(),fail},[row.path],Number.POSITIVE_INFINITY)).toEqual(row.differs?[row.path]:[]);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
'''.encode(),None)
json.dump({"version":1,"id":"pool-link-proof-stage","lane":"agent","title":"The proof of a stage overlay accepts a link to the live file outside the mirrored folders","after":[],"bases":dict(sorted(bases.items())),"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2);print(len(bases))
