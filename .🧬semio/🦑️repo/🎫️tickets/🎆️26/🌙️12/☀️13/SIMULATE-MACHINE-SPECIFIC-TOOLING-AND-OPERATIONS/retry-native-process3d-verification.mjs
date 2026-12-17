const log=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️13/SIMULATE-MACHINE-SPECIFIC-TOOLING-AND-OPERATIONS/🗑️generated/native-process3d-twist-drill.log";
const env={...process.env,SEMIO_MACHINE_STATE_DIRECTORY:"/Users/ueli/Library/Caches/semio/state/3f08bbea",SEMIO_OFFLOAD:"never",SEMIO_UNIT_CACHE_REMOTE:"off"};
const path=["repo","cargo","--store=shared","--configuration=prototype","--parallelism=1","--","test","-p","semio-s-artifact-process-process3d-inferences","--test","process3d_inferences_unit"];
const out=Bun.file(log).writer();
for(let attempt=1; attempt<=10; attempt++){
  out.write("Native inference test attempt "+attempt+"\n");
  const child=Bun.spawn(path,{env,stdout:"pipe",stderr:"pipe"});
  let reason="";
  const collect=async stream=>{
    const decoder=new TextDecoder();
    for await(const data of stream){
      const s=decoder.decode(data,{stream:true});
      reason=(reason+s).slice(-20000);
      out.write(s);
      await out.flush();
    }
  };
  await Promise.all([collect(child.stdout),collect(child.stderr)]);
  const result=await child.exited;
  if(result===0 || !reason.includes("past the wait limit")){await out.end();process.exit(result);}
  await Bun.sleep(2000);
}
await out.end();process.exit(1);
