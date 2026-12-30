import {readFileSync} from "node:fs";

/** 🧫️ A worker process that ends in the way its job names. */
process.on("message",message=>{
 if(message?.type==="shutdown")process.exit(0);
 if(message?.type!=="run")return;
 const {exit,signal}=JSON.parse(readFileSync(message.jobFile,"utf8"));
 if(signal!==undefined)process.kill(process.pid,signal);else process.exit(exit);
});
process.send({type:"ready",pid:process.pid,identity:"loss"});
