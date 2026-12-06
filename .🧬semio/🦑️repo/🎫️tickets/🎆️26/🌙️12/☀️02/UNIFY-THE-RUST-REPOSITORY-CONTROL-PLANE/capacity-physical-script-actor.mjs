/** 🔐️ Private observer using the existing script physical lock backend. */
import {resolve,join} from "node:path";
import {pathToFileURL} from "node:url";
import {createInterface} from "node:readline";
const modulePath=resolve(process.cwd(),"🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts");
const {preparePersistentPhysicalLockV1}=await import(pathToFileURL(modulePath).href),backend=preparePersistentPhysicalLockV1(join(process.argv[2],"ledger.lock"));
let held=false;console.log(JSON.stringify({ready:true}));
for await(const line of createInterface({input:process.stdin})){
 const op=JSON.parse(line).op;let result;
 if(op==="acquire"){if(held)result="already-held";else if(backend.tryLock()){backend.verify();held=true;result="acquired";}else result="busy";}
 else if(op==="holds")result=held?"held":"not-held";
 else if(op==="release"){if(held){backend.close();held=false;result="released";}else result="not-held";}
 else if(op==="exit"){console.log(JSON.stringify({result:"bye"}));break;}
 else result="invalid";
 console.log(JSON.stringify({result}));
}
backend.close();
