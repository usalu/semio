const endpoint=process.argv[2], outcome=process.argv[3];
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/Cargo.toml";
const start=Date.now();
let ready=false;
while(Date.now()-start<3600000){
  try{ready=(await fetch(endpoint,{signal:AbortSignal.timeout(1500)})).ok;}catch{}
  if(ready)break;
  if(await Bun.file(outcome).exists()){
    const last=(await Bun.file(outcome).text()).slice(-4800);
    if(/(?:error: could not compile|native-build\] shutdown: breach|Bun v[\d.]+ \(macOS arm64\)$|Cancelled \(SIGINT\); leases released)/m.test(last)){
      console.log("The current dev build failed, leaving native verification available for the next local run.");
      process.exit(1);
    }
  }
  await Bun.sleep(8000);
}
if(!ready){console.log("The current dev build exceeded the native test observation window.");process.exit(1);}
const env={...process.env,SEMIO_MACHINE_STATE_DIRECTORY:"/Users/ueli/Library/Caches/semio/state/3f08bbea",SEMIO_OFFLOAD:"never",SEMIO_UNIT_CACHE_REMOTE:"off",CARGO_INCREMENTAL:"0"};
const command=["repo","cargo","--store=shared","--configuration=prototype","--parallelism=1","--","test","--manifest-path",root,"--no-fail-fast",
  "-p","semio-s-artifact-process-process3d-machine-planning","-p","semio-s-artifact-process-process3d-inferences","--lib","--test","process3d_inferences_unit"];
for(let attempt=1;attempt<=3;attempt++){
  console.log("Native Process3D verification attempt "+attempt);
  const child=Bun.spawn(command,{env,stdout:"pipe",stderr:"pipe"});
  let last="";
  const pipe=async(stream,output)=>{const decoder=new TextDecoder();for await(const data of stream){const s=decoder.decode(data,{stream:true});last=(last+s).slice(-6000);output.write(s);}};
  await Promise.all([pipe(child.stdout,process.stdout),pipe(child.stderr,process.stderr)]);
  const status=await child.exited;
  if(status===0||!last.includes("past the wait limit"))process.exit(status);
}
process.exit(1);
