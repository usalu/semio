/** 🔗️ Contract: the overlay holds files of a folder it does not mirror (`.cache`) as links to the live files; after a run replaced such a link by a file of its own and the refresh linked it again, the link is the live state, while a file of its own with other content, a link elsewhere and any link in a mirrored folder still differ.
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
