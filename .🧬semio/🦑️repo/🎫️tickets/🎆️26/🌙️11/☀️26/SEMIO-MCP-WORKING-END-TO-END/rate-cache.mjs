import {watch} from "node:fs";
const root=process.argv[2],secs=Number(process.argv[3]),depth=Number(process.argv[4]||4);
const c=new Map();let t=0;
const h=watch(root,{recursive:true},(k,n)=>{t++;const key=String(n).split("/").slice(0,depth).join("/");c.set(key,(c.get(key)||0)+1);});
setTimeout(()=>{h.close();console.log("total",t);console.log([...c].sort((a,b)=>b[1]-a[1]).slice(0,15).map(([k,v])=>v+"\t"+k).join("\n"));process.exit(0)},secs*1000);
