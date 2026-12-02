import {readdirSync,watch} from "node:fs";
const root=process.argv[2],secs=Number(process.argv[3]),depth=Number(process.argv[4]||3),only=process.argv[5];
const counts=new Map(),tops=new Map();
const hs=[];
for(const e of readdirSync(root,{withFileTypes:true})){
 if(!e.isDirectory()||e.name===".cache"||e.name===".git"||(only&&e.name!==only))continue;
 hs.push(watch(root+"/"+e.name,{recursive:true,persistent:true},(k,n)=>{
  const p=e.name+"/"+String(n);const key=p.split("/").slice(0,depth).join("/");
  counts.set(key,(counts.get(key)||0)+1);tops.set(e.name,(tops.get(e.name)||0)+1);
 }));
}
console.log("watching",hs.length);
setTimeout(()=>{
 hs.forEach(h=>h.close());
 console.log("TOP",JSON.stringify([...tops].sort((a,b)=>b[1]-a[1]),null,0));
 console.log([...counts].sort((a,b)=>b[1]-a[1]).slice(0,25).map(([k,v])=>v+"\t"+k).join("\n"));
 process.exit(0);
},secs*1000);
