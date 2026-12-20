import {createHash,randomBytes} from "node:crypto";
import {readFileSync} from "node:fs";
import {fleetSignedFetchV1} from "../../../🛰️fleet/🪪️identity/🟦️.ts";

const [port,rootsFile,concurrency,seconds,tag,mix]=[process.argv[2]!,process.argv[3]!,Number(process.argv[4]),Number(process.argv[5]),process.argv[6]!,process.argv[7]??"miss"];
const roots=JSON.parse(readFileSync(rootsFile,"utf8")) as string[],fetchers=roots.map(root=>fleetSignedFetchV1({root,audience:"cache"}));
const base=`http://127.0.0.1:${port}/semio`,end=Date.now()+seconds*1000,ms:number[]=[],health:number[]=[],stored:string[]=[];let bad=0,sequence=0;
const miss=():string=>(tag+"0".repeat(63)+(sequence++).toString(16)).slice(-64);
const once=async(f:typeof fetch,index:number):Promise<void>=>{
 const began=performance.now();
 try{
  if(mix==="real"&&(stored.length<20||Math.random()<.4)){
   const body=randomBytes(Math.floor(1024*2**(Math.random()*8))),digest=createHash("sha256").update(body).digest("hex"),response=await f(`${base}/cas/${digest}`,{method:"PUT",body});await response.arrayBuffer();
   if(response.status!==200)bad++;else{stored.push(digest);if(stored.length>2000)stored.shift();}
  }else if(mix==="real"){const response=await f(`${base}/cas/${stored[Math.floor(Math.random()*stored.length)]!}`,{method:index%3===0?"HEAD":"GET"});await response.arrayBuffer();if(response.status!==200)bad++;}
  else{const response=await f(`${base}/cas/${miss()}`,{method:index%3===0?"GET":"HEAD"});await response.arrayBuffer();if(response.status!==404)bad++;}
 }catch{bad++;}
 ms.push(performance.now()-began);
};
await Promise.all([...Array.from({length:concurrency},async(_,index)=>{const f=fetchers[index%fetchers.length]!;while(Date.now()<end)await once(f,index);}),(async()=>{const f=fetchers[0]!;while(Date.now()<end){const began=performance.now();await f(`http://127.0.0.1:${port}/healthz`).then(response=>response.arrayBuffer()).catch(()=>{bad++;});health.push(performance.now()-began);await new Promise(done=>setTimeout(done,200));}})()]);
console.log(JSON.stringify({tag,bad,ms,health}));
