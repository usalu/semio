/** 🪜️ Contract: a relative path walk refuses a replaced directory but tolerates churn (entries added to or removed from a directory) in the ancestors it only descends through, such as the shared `.cache` of a workspace root that peers write to all the time (g1-server dependency sync: `Current exact relative path descriptor changed` for leaf `.cache`); only the final directory of the path stays exact. */
import{expect,test}from"bun:test";
import{mkdirSync,mkdtempSync,renameSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{withArtifactRelativeDirectoryV1}from"../../🟦️.ts";
import fixture from"./🔣️.json" with{type:"json"};

const posix=process.platform!=="win32";
const walk=async(root:string,change:()=>void)=>withArtifactRelativeDirectoryV1(root,()=>{},async directory=>{
 const [first,second,third]=fixture.path as [string,string,string],rows:any[]=[];
 rows.push({name:first,identity:await directory.entry(first)});
 await directory.withDirectory(first,async one=>{rows.push({name:second,identity:await one.entry(second)});await one.withDirectory(second,async two=>{rows.push({name:third,identity:await two.entry(third)});});});
 change();
 let reached="";
 await directory.withDirectoryPath(rows,async leaf=>{reached=(await leaf.names()).join(",");});
 return reached;
});

test.skipIf(!posix)("ancestor churn does not fail a path walk and a replaced ancestor still does",async()=>{
 const root=mkdtempSync(join(tmpdir(),"ancestor-churn-"));
 try{
  const make=()=>{mkdirSync(join(root,...fixture.path),{recursive:true});writeFileSync(join(root,...fixture.path,"inside"),"x");};
  make();
  expect(await walk(root,()=>{writeFileSync(join(root,fixture.path[0]!,"peer-run.log"),"y");writeFileSync(join(root,fixture.path[0]!,fixture.path[1]!,"peer-lease"),"z");})).toBe("inside");
  await expect(walk(root,()=>{const aside=join(root,"aside");renameSync(join(root,fixture.path[0]!),aside);mkdirSync(join(root,...fixture.path),{recursive:true});writeFileSync(join(root,...fixture.path,"inside"),"x");})).rejects.toThrow();
  await expect(walk(root,()=>{writeFileSync(join(root,...fixture.path,"intruder"),"q");})).rejects.toThrow();
 }finally{rmSync(root,{recursive:true,force:true});}
});
