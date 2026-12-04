import {createHash} from "node:crypto";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
const {ownerAdmissionFrontierV1}=await import(pathToFileURL(join(process.cwd(),process.argv[2]!,"🟦️.ts")).href);
const times:number[]=[];
for(let trial=0; trial<4; trial++){
 const work=ownerAdmissionFrontierV1(),hash=createHash("sha256");
 for(let i=0;i<3600;i++)work.add("owner-"+String((i*811)%3600).padStart(4,"0"),i%2);
 const start=performance.now();
 for(const pass of [0,1])while(true){
  const next=work.take(pass);if(next===undefined)break;
  hash.update(next).update(work.peek(pass,16).join("\0"));
 }
 const elapsed=performance.now()-start;if(trial)times.push(elapsed);
 console.log(JSON.stringify({trial,elapsed,digest:hash.digest("hex")}));
}
console.log("median ms",times.sort((a,b)=>a-b)[1]);
