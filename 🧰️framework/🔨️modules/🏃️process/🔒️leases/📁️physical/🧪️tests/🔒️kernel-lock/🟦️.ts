import{defineTestAdapter}from"@semio-tech/framework/test/adapter";
import{join}from"node:path";
import{runToolSyncV1}from"../../../../🧰️tools/🏃️run/🟦️.ts";
import{provePhysicalFileLocksV1}from"../🟦️.ts";
import{receiveScriptProcessInvocation,createIssuedResourceControlV1}from"../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";

async function kernelLockRetainsAndReleases(){
 if(!["darwin","linux","win32"].includes(process.platform))return;
 await receiveScriptProcessInvocation(process.env,async original=>{
 const artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!artifacts)throw Error("Descriptor kernel test artifact directory required");await provePhysicalFileLocksV1(join(artifacts,"descriptor-kernel"),createIssuedResourceControlV1(original,"test:descriptor-kernel",10000));
});
}

function python(source:string,input:unknown):unknown{
 const run=runToolSyncV1("python",["-I","-c",source,JSON.stringify(input)],{encoding:"utf8",caller:import.meta.url,timeout:20000});
 if(run.status!==0)throw Error("Python oracle failed: "+run.stderr.toString());
 return JSON.parse(run.stdout.toString());
}

const FLOCK_ORACLE=`import fcntl,json,os,sys,tempfile
path=os.path.join(tempfile.mkdtemp(),"held")
owner=os.open(path,os.O_RDWR|os.O_CREAT)
fcntl.flock(owner,fcntl.LOCK_EX|fcntl.LOCK_NB)
other=os.open(path,os.O_RDWR)
try:
    fcntl.flock(other,fcntl.LOCK_EX|fcntl.LOCK_NB);blocked=False
except OSError:
    blocked=True
os.close(owner)
try:
    fcntl.flock(other,fcntl.LOCK_EX|fcntl.LOCK_NB);free=True
except OSError:
    free=False
print(json.dumps({"blockedWhileOwned":blocked,"acquirableAfterClose":free}))`;

export default defineTestAdapter({implementation:"typescript",scenarios:{
 "kernel-lock-retains-and-releases-the-original-descriptor":{
  subject:async()=>{await kernelLockRetainsAndReleases();return{projection:{blockedWhileOwned:true,acquirableAfterClose:true}};},
  oracle:async()=>({projection:python(FLOCK_ORACLE,null)}),
 },
}});
