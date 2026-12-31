/** 👶️ A front that books itself and runs a preparer as its child, which books as the preparing command does and holds real memory, both on a scratch ledger and a simulated host. */
import {spawn} from "node:child_process";
import {bookMcpFrontV1} from "../🟦️.ts";
import {BUILD_HOST_CAPACITY_POLICY_V1} from "../../../../../../🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🎛️control/🟦️.ts";

const [role,held,booked]=process.argv.slice(2) as["front"|"preparer",string,string];
const sample=async()=>({swappedOutMegabytes:null,host:{version:1 as const,atMs:Date.now(),platform:process.platform as "darwin",cores:64,totalMegabytes:262144,availableMegabytes:200000,pressure:"normal" as const,swapUsedMegabytes:null,swapOutMegabytesPerSecond:null,load:null,openFiles:null,openFilesMaximum:null,attachedImages:null}});
const policy={...BUILD_HOST_CAPACITY_POLICY_V1,wait:{...BUILD_HOST_CAPACITY_POLICY_V1.wait,heartbeatMilliseconds:200}};
const stop=new AbortController();
process.stdin.on("end",()=>stop.abort()).resume();
if(role==="preparer"){
 const {reserveRootCommandCapacityV1}=await import("../../../../../../🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts");
 const memory=Buffer.alloc(Number(held)*1048576,1);
 const reservation=reserveRootCommandCapacityV1({label:"root:dev:mcp:stdio",megabytes:Number(booked),service:true,policy,sample,requireAdmission:true});
 await reservation.granted;
 process.stdout.write("admitted\n");
 await new Promise(done=>stop.signal.addEventListener("abort",done,{once:true}));
 reservation.release();await reservation.ended();
 process.stdout.write(String(memory[0]));
}else{
 const running:number[]=[];
 const booking=bookMcpFrontV1(stop.signal,()=>running,process.env,{policy,sample});
 await Bun.sleep(500);
 const preparer=spawn(process.execPath,[import.meta.path,"preparer",held,booked],{stdio:["pipe","pipe","inherit"]});
 running.push(preparer.pid!);
 preparer.stdout!.once("data",()=>process.stdout.write(JSON.stringify({front:process.pid,preparer:preparer.pid})+"\n"));
 await booking.catch(()=>{});
 preparer.stdin!.end();
 await new Promise(done=>preparer.once("close",done));
}
process.exit(0);
