import {startAdmissionBrokerV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts";
import requests from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🧫️fixtures/🔣️.json" with {type:"json"};
import {createConnection} from "node:net";
import {setTimeout as delay} from "node:timers/promises";
for(const parent of [undefined,0,4*1024**3]){
 const broker=await startAdmissionBrokerV1({physicalBytes:8*1024**3,totalBytes:8*1024**3,history:new Map(),strictFinals:true,parentMemoryAllowanceBytes:parent,bounds:{predictMilliseconds:100},available:()=>parent===undefined?undefined:0,warden:()=>"calm",cancels:()=>[],log:line=>process.stderr.write(line+"\n")});
 broker.registerPass({id:"artifact",profile:"release",target:"host"});
 const socket=createConnection(broker.endpoint),wire:string[]=[];
 socket.on("data",chunk=>wire.push(chunk.toString()));
 socket.on("connect",()=>socket.write(JSON.stringify({...requests.requests.valid[0],pass:"artifact",target:"host",crateTypes:["bin"],primary:true,emitsLink:true})+"\n"));
 await delay(250);
 console.log(JSON.stringify({parent:parent??null,wire,stats:broker.stats()}));
 socket.destroy();
 await broker.close();
}
