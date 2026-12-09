import {openSync,closeSync,readFileSync,rmSync} from "node:fs";
import {join} from "node:path";
const [dir,nonce,digest,expires,parentStart="parent",lockName="lock",fenceName="fence"]=process.argv.slice(2),deadline=Number(expires);
process.send?.({version:1,kind:"ready",pid:process.pid,nonce,digest});
let commit=false;process.on("message",m=>{if(m?.kind==="commit"&&m.nonce===nonce)commit=true;});
while(!commit&&Date.now()<deadline)await Bun.sleep(5);
if(!commit)process.exit(2);
while(Date.now()<deadline){
 let fd;try{fd=openSync(join(dir,lockName),"wx");}catch{await Bun.sleep(5);continue;}
 closeSync(fd);let ok=false;
 try{const x=JSON.parse(readFileSync(join(dir,fenceName),"utf8"));ok=Object.keys(x).sort().join(",")==="childPid,childStart,digest,expiresMs,nonce,parentPid,parentStart,version"&&x.version===1&&x.parentPid===process.ppid&&x.parentStart===parentStart&&x.childPid===process.pid&&x.childStart==="child-"+process.pid&&x.nonce===nonce&&x.digest===digest&&x.expiresMs===deadline&&Date.now()<=deadline;}catch{}
 if(ok)rmSync(join(dir,fenceName),{force:true});rmSync(join(dir,lockName),{force:true});process.send?.({kind:ok?"accepted":"refused",pid:process.pid});process.disconnect?.();process.exit(ok?0:3);
}
process.exit(4);
