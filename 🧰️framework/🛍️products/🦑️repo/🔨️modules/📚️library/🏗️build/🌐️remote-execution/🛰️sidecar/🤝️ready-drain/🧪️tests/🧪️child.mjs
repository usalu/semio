import {appendFileSync} from "node:fs";
const record=value=>{if(process.env.EVENTS)appendFileSync(process.env.EVENTS,value+"\n");};
record("started");
process.on("SIGTERM",()=>{record("term");process.exit(0);});
process.on("message",message=>{
 if(message?.type!=="ready-drain-request-v1")return;
 record("drain");
 if(process.env.MODE==="exit"){process.exit(0);}
 if(process.env.MODE==="wrong")process.send?.({type:"unrelated"});
 if(process.env.MODE!=="silent")setTimeout(()=>{record("cleanup");process.send?.({type:"ready-drain-ack-v1"});},400);
});
setInterval(()=>{},1000);
