// H118 harness: starts `generations` real resident service hosts of one checkout, one every `spacing` s (a landing each time), and samples every 2 s how many are alive and their summed resident size.
// usage: bun measure-hosts.ts <build library> <label> [generations=4] [spacing=20] [tail=90]
import{spawn}from"node:child_process";
import{mkdirSync,rmSync}from"node:fs";
import{dirname,join}from"node:path";
import{fileURLToPath}from"node:url";
const[,,tree,label,g="4",s="20",t="90"]=process.argv,generations=Number(g),spacing=Number(s),tail=Number(t);
const here=dirname(fileURLToPath(import.meta.url)),runtime="/private/tmp/h118m-"+label;rmSync(runtime,{recursive:true,force:true});mkdirSync(runtime,{recursive:true});
const children:{name:string;pid:number;alive:boolean;reason?:string}[]=[],procs:ReturnType<typeof spawn>[]=[];
const start=(index:number)=>{const child=spawn(process.execPath,[join(here,"host-child.ts"),tree,runtime,"g"+index],{stdio:["ignore","pipe","inherit"]}),row={name:"g"+index,pid:child.pid!,alive:true as boolean,reason:undefined as string|undefined};children.push(row);procs.push(child);child.stdout!.on("data",chunk=>{const text=String(chunk);const m=/closed (\S+)/u.exec(text);if(m)row.reason=m[1];});child.on("exit",()=>{row.alive=false;});};
const rss=(pids:number[])=>pids.length===0?0:Number(String(Bun.spawnSync(["ps","-o","rss=","-p",pids.join(",")]).stdout).split("\n").map(x=>Number(x.trim())||0).reduce((a,b)=>a+b,0))/1024;
const samples:{t:number;alive:number;rssMb:number}[]=[];const began=Date.now();let started=0;
const total=generations*spacing+tail;
for(let at=0;at<=total;at+=2){
 if(started<generations&&at>=started*spacing){start(started);started++;}
 await new Promise(resolve=>setTimeout(resolve,2000));
 const live=children.filter(row=>row.alive);samples.push({t:Math.round((Date.now()-began)/1000),alive:live.length,rssMb:Math.round(rss(live.map(row=>row.pid)))});
}
for(const child of procs)try{child.kill("SIGTERM");}catch{}
await new Promise(resolve=>setTimeout(resolve,1500));
const peak=Math.max(...samples.map(row=>row.alive)),mean=samples.reduce((sum,row)=>sum+row.alive,0)/samples.length;
const lifetimes=children.map(row=>row.reason);
console.log(JSON.stringify({label,generations,spacing,peakAlive:peak,meanAlive:Math.round(mean*100)/100,peakRssMb:Math.max(...samples.map(row=>row.rssMb)),retired:lifetimes.filter(x=>x==="superseded").length,reasons:lifetimes,samples:samples.filter((_,i)=>i%5===0)}));
rmSync(runtime,{recursive:true,force:true});
