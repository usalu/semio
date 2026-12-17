import {call} from "./mesh-call.mjs";
const peers=process.argv.slice(2),out=[];
const pool=async()=>{while(peers.length){const peer=peers.shift();const o=await call(peer,"status",undefined,100).catch(e=>({status:-1,error:String(e)}));const d=o.answer?.result?.disk;out.push({peer,status:o.status,free:d?+(d.freeBytes/2**30).toFixed(2):null,floor:d?+(d.floorBytes/2**30).toFixed(1):null,gate:o.answer?.result?.boot?.gate?.sha256?.slice(0,8)??null,error:o.error?.slice(0,80)});}};
await Promise.all([pool(),pool(),pool(),pool(),pool(),pool()]);
console.log(JSON.stringify(out.sort((a,b)=>a.peer<b.peer?-1:1)));
