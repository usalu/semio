import {watch} from "node:fs";
const root=process.argv[2]!,seconds=Number(process.argv[3]??60),depth=Number(process.argv[4]??2);
const counts=new Map<string,number>();let total=0;
const handle=watch(root,{recursive:true,persistent:true},(_k,name)=>{
 if(!name)return;total++;
 const key=String(name).split("/").slice(0,depth).join("/");
 counts.set(key,(counts.get(key)??0)+1);
});
setTimeout(()=>{
 handle.close();
 const rows=[...counts].sort((a,b)=>b[1]-a[1]).slice(0,25);
 console.log(JSON.stringify({seconds,total,perSecond:+(total/seconds).toFixed(1),top:rows},null,1));
 process.exit(0);
},seconds*1000);
