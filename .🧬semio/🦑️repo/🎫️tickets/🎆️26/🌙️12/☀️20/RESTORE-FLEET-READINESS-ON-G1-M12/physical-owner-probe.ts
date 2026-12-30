import {createInterface} from "node:readline";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";

const [modulePath,path]=process.argv.slice(2);
const {physicalLockBackendV1}=await import(pathToFileURL(resolve(modulePath)).href);
const lock=physicalLockBackendV1();
try {
 lock.retain(path);
 if(!lock.tryLock("exclusive")) {
  console.log("busy");
 } else {
  lock.verify();
  console.log("locked");
  for await (const line of createInterface({input:process.stdin})) {
   if(line==="check") {
    try{lock.verify();console.log("verified");}catch{console.log("unverified");}
   } else if(line==="exit-without-close") {
    process.exit(44);
   } else if(line==="release") {
    lock.close();
    process.exit(0);
   } else throw Error("Unexpected scratch command");
  }
 }
} finally {
 lock.close();
}
