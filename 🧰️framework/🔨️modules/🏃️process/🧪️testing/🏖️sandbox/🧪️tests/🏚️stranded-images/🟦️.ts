/** 🏚️ Contract: an image left attached below a sandbox parent by a dead run is stranded and detached; one whose owner process lives, one in a unit younger than the grace period without an owner, and one outside the root are left alone. The table is language-agnostic.
 * @see ../../🖼️images/🟦️.ts */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,realpathSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,relative,sep} from "node:path";
import protocol from "../../🔣️.json" with {type:"json"};
import levels from "./🧫️fixtures/🗂️levels.json" with {type:"json"};
import {createTestSandboxV1} from "../../📁️root/🟦️.ts";
import {testSandboxParentV1} from "../../📐️layout/🟦️.ts";
import fixtures from "./🧫️fixtures/🔣️.json" with {type:"json"};
import {detachStrandedDiskImagesV1,strandedDiskImagesV1} from "../../🖼️images/🟦️.ts";

const layout=protocol.layout;

test("the shared table names the stranded images",()=>{
 const units=fixtures.units as Record<string,{pid?:number;ageMilliseconds:number}>,got=strandedDiskImagesV1("/r",fixtures.attached,unit=>units[unit]!,pid=>fixtures.alive.includes(pid),fixtures.graceMilliseconds);
 expect(got.map(row=>row.image)).toEqual(fixtures.stranded);
});

/** 🗂️ Builds the folders of one level case below a fresh sandbox parent and dates them, the deepest first. */
function invented(rows:readonly Readonly<{folders:Readonly<Record<string,Readonly<{owner?:object;text?:string;ageMilliseconds:number}>|undefined>>;image:string}>[],now:number):string{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"stranded-")));
 for(const row of rows){
  for(const [folder,facts] of Object.entries(row.folders)){if(!facts)continue;mkdirSync(join(root,folder),{recursive:true});const text=facts.text??(facts.owner===undefined?undefined:JSON.stringify(facts.owner));if(text!==undefined)writeFileSync(join(root,folder,layout.owner),text);}
  mkdirSync(dirname(join(root,row.image)),{recursive:true});writeFileSync(join(root,row.image),"");
 }
 for(const row of rows)for(const [folder,facts] of Object.entries(row.folders).sort((left,right)=>right[0].length-left[0].length)){if(!facts)continue;const at=new Date(now-facts.ageMilliseconds);utimesSync(join(root,folder),at,at);}
 return root;
}

test("the owner of an image is looked for where the layout writes it, as python finds it too",()=>{
 const oracle=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🧫️fixtures/🗂️levels.json"),String(layout.ownerDepth)],{encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 const expected=JSON.parse(oracle.stdout) as string[][],now=Date.now();
 for(const [index,row] of levels.cases.entries()){
  const rows=[row,..."beside" in row?[row.beside!]:[]],root=invented(rows,now),released:string[]=[];
  try{
   detachStrandedDiskImagesV1(root,{graceMilliseconds:levels.graceMilliseconds,now,alive:pid=>levels.alive.includes(pid),attached:()=>rows.map(item=>({image:join(root,item.image),target:dirname(join(root,item.image)),device:""})),detach:(_target,image)=>{released.push(relative(root,image));return true;}});
   expect(released,row.name).toEqual(expected[index]!);
   expect(released.includes(row.image),row.name).toBe(row.stranded);
  }finally{rmSync(root,{recursive:true,force:true});}
 }
});

test("a test sandbox carries its owner file at the depth the layout names",()=>{
 const parent=realpathSync(mkdtempSync(join(process.platform==="win32"?tmpdir():"/tmp","od-")));
 const sandbox=createTestSandboxV1({route:"owner-depth",parent,heartbeat:false,reclaim:false,disposeAtTestEnd:false,session:{id:"owner-depth",worktree:parent,resources:{tests:{root:"abcdef"}}} as never});
 try{
  expect(relative(testSandboxParentV1(parent),sandbox.root).split(sep).length).toBe(layout.ownerDepth);
  expect(existsSync(join(sandbox.root,layout.owner))).toBe(true);
 }finally{sandbox.dispose();rmSync(parent,{recursive:true,force:true});}
});
