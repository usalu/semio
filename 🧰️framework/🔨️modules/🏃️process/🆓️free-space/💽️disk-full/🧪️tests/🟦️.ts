/** 🧪️ Tests for the full-disk classification: the language-agnostic cases in `🔣️.json` run here and in the independent Python oracle. */
import{spawnSync}from"node:child_process";
import{existsSync,mkdtempSync,realpathSync,rmSync,symlinkSync,unlinkSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{fileURLToPath}from"node:url";
import{afterAll,expect,test}from"bun:test";
import{requirePinnedTestToolV1}from"../../../🧪️testing/🧰️toolchain/🟦️.ts";
import cases from"./🔣️.json"with{type:"json"};
import{diskFullOfV1,isDiskFullV1,volumeMountOfV1}from"../🟦️.ts";

const directories:string[]=[];
afterAll(()=>{for(const path of directories)rmSync(path,{recursive:true,force:true});});
const build=(row:{code?:string;message?:string;cause?:unknown}):unknown=>{const error=Object.assign(new Error(row.message??"failure"),row.code?{code:row.code}:{});return row.cause?Object.assign(error,{cause:build(row.cause as{code?:string;message?:string})}):error;};

test("authored failures are classified as a full disk by TypeScript and by the independent Python oracle",()=>{
 const run=spawnSync(requirePinnedTestToolV1("python"),["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:JSON.stringify(cases.cases),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const python=JSON.parse(run.stdout) as boolean[];
 cases.cases.forEach((row,index)=>{expect(isDiskFullV1(build(row)),row.name).toBe(row.full);expect(python[index],row.name).toBe(row.full);});
});

test("a full-disk failure names the partition of its path and the free bytes, anything else names nothing",()=>{
 const found=diskFullOfV1(Object.assign(new Error("ENOSPC: no space left on device, write"),{code:"ENOSPC",path:"/data/cache/x"}),{free:path=>({availableBytes:path==="/data/cache/x"?4096:0,totalBytes:1<<30}),mount:()=>"/data"});
 expect(found).toEqual({partition:"/data",freeBytes:4096,totalBytes:1<<30});
 expect(diskFullOfV1(new Error("database or disk is full"),{probes:["/probe"],free:()=>undefined,mount:path=>path})).toEqual({partition:"/probe",freeBytes:undefined,totalBytes:undefined});
 expect(diskFullOfV1(new Error("EACCES: permission denied"))).toBeUndefined();
});

test("the mount of a path is the highest ancestor on its device, also for a path that does not exist yet",()=>{
 const root=mkdtempSync(join(tmpdir(),"disk-full-"));directories.push(root);
 const mount=volumeMountOfV1(root);
 expect(realpathSync.native(root).startsWith(mount)).toBe(true);
 expect(volumeMountOfV1(join(root,"missing","deeper"))).toBe(mount);
});

const otherVolume=process.env.SEMIO_DISK_TEST_OTHER_VOLUME??(process.platform==="linux"&&existsSync("/dev/shm")?"/dev/shm":undefined);
test.skipIf(otherVolume===undefined)("the mount follows a directory link even when its destination leaf is missing",()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"disk-link-"));directories.push(root);
 const link=join(root,"volume");
 symlinkSync(otherVolume!,link,process.platform==="win32"?"junction":"dir");
 try{
  const args=["-I","-c","import json,os,sys; print(json.dumps(os.path.realpath(sys.argv[1])))",link];
  const oracle=spawnSync(requirePinnedTestToolV1("python"),args,{encoding:"utf8"});
  expect(oracle.status,oracle.stderr).toBe(0);
  const target=JSON.parse(oracle.stdout) as string;
  expect(volumeMountOfV1(link)).toBe(volumeMountOfV1(target));
  expect(volumeMountOfV1(join(link,"uncreated","artifact"))).toBe(volumeMountOfV1(target));
 }finally{unlinkSync(link);}
});
