/** 🤝️ Law: a peer-written directory (the dependency store) stays readable while peers add and remove names, and keeps reading the very inode it opened; the plain capability refuses every change of the directory facts. */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,realpathSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {withArtifactRelativeDirectoryV1,withPeerWrittenArtifactRelativeDirectoryV1} from "../../🟦️.ts";

const fresh=()=>realpathSync(mkdtempSync(join(tmpdir(),"peer-roster-")));
const cases=[
 {id:"a peer adds a name",touch:(root:string)=>writeFileSync(join(root,"late"),"x"),peer:"accepted",plain:"refused"},
 {id:"a peer renames the directory and puts another in its place (the descriptor stays on its own inode)",touch:(root:string)=>{renameSync(root,root+".old");mkdirSync(root);writeFileSync(join(root,"f"),"x");},peer:"accepted",plain:"refused"},
] as const;
for(const row of cases)for(const[name,open]of[["peer",withPeerWrittenArtifactRelativeDirectoryV1],["plain",withArtifactRelativeDirectoryV1]]as const)
 test(row.id+": the "+name+" capability is "+row[name],async()=>{
  const root=fresh();writeFileSync(join(root,"f"),"x");
  try{
   const run=open(root,()=>{},async directory=>{await directory.entry("f");row.touch(root);return await directory.entry("f");});
   if(row[name]==="accepted")expect((await run)?.kind).toBe("file");else await expect(run).rejects.toThrow("Original relative directory facts changed");
  }finally{rmSync(root+".old",{recursive:true,force:true});rmSync(root,{recursive:true,force:true});}
 });
