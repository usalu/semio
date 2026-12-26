import {appendFileSync,readFileSync,statSync,openSync,readSync,closeSync} from "node:fs";
import {join} from "node:path";
const root=process.argv[2]!,out=process.argv[3]!,seconds=Number(process.argv[4]??720),every=Number(process.argv[5]??5);
const {readRemoteExecutionFleetLoadV1}=await import(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚢️status/🟦️.ts"));
const sidecars=join(root,".cache/f/sidecars"),log=join(sidecars,"build-scheduler.log");
let offset=statSync(log).size;
const end=Date.now()+seconds*1000;
while(Date.now()<end){
 const at=Date.now(),row:Record<string,unknown>={at};
 try{row.table=(await readRemoteExecutionFleetLoadV1({root,environment:process.env,timeoutMilliseconds:8000}))?.table;}catch(error){row.error=String(error);}
 try{row.journal=JSON.parse(readFileSync(join(sidecars,"build-scheduler.operations.json"),"utf8")).operations;}catch{}
 const size=statSync(log).size;if(size<offset)offset=0;
 if(size>offset){const file=openSync(log,"r"),bytes=Buffer.alloc(size-offset);readSync(file,bytes,0,bytes.length,offset);closeSync(file);row.log=bytes.toString("utf8").split("\n").filter(Boolean);offset=size;}
 appendFileSync(out,JSON.stringify(row)+"\n");
 await Bun.sleep(Math.max(0,at+every*1000-Date.now()));
}
