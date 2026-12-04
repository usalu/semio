import{spawn}from"node:child_process";
import{createProcessWorkerV1,endWithPoolV1}from"../../🏗️composition/🌐️host/👷️slice-pool/🧵️process/🟨️.mjs";
if(process.env.TEST_TETHER_ROLE==="pool"){
 const worker=createProcessWorkerV1(new URL(import.meta.url),{},{...process.env,TEST_TETHER_ROLE:"worker"});
 worker.on("message",message=>process.send?.({...message,worker:worker.pid}));
 setInterval(()=>undefined,1000);
}else{
 if(process.env.TEST_TETHER==="on")endWithPoolV1();
 process.channel?.unref?.();
 const descendant=spawn(process.execPath,["-e","setInterval(()=>undefined,1000)"],{stdio:"ignore"});
 process.send?.({type:"ready",descendant:descendant.pid});
 setInterval(()=>undefined,1000);
}
