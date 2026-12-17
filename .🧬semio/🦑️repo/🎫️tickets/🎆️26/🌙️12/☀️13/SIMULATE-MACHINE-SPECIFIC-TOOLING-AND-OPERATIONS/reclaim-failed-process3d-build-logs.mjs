import assert from "node:assert/strict";
import { lstat,readFile,realpath,rename,rm,statfs } from "node:fs/promises";
import { join } from "node:path";
const mount="/Users/ueli/Library/Caches/semio/state/3f08bbea/b/r/m";
const base=join(mount,"components","runs");
const candidates=new Map([
    ["wTha48J","semio-s-artifact-process-process3d-inferences"],
    ["whEDyof","semio-s-artifact-process-process3d-editor"],
]);
async function freeMiB(){
    const stat=await statfs(mount);
    return Math.floor(stat.bavail*stat.bsize/1048576);
}
const before=await freeMiB();
for(const [run,crate] of candidates){
    const root=join(base,run), report=await readFile(join(root,"r","report.md"),"utf8");
    assert(report.includes("| Failed units | 1 |")&&report.includes("error: could not compile `"+crate+"`"));
    const logs=join(root,"l"),stat=await lstat(logs);
    assert(stat.isDirectory()&&!stat.isSymbolicLink());
    assert.equal(await realpath(logs),logs);
    const check=Bun.spawn(["/usr/sbin/lsof","-Fpc","+D",root],{stdout:"pipe",stderr:"pipe"});
    const [out,err,status]=await Promise.all([new Response(check.stdout).text(),new Response(check.stderr).text(),check.exited]);
    assert.deepEqual({out,err,status},{out:"",err:"",status:1});
    const live=await lstat(logs);
    assert.deepEqual([stat.dev,stat.ino,stat.mtimeMs],[live.dev,live.ino,live.mtimeMs]);
    const retired=join(root,"retired-failed-build-logs");
    assert(!(await Bun.file(retired).exists()));
    await rename(logs,retired);
    await rm(retired,{recursive:true});
    console.log("Retired completed failed-run logs "+run);
}
console.log("Compiler volume free MiB before="+before+" after="+await freeMiB());
