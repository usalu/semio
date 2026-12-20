// offline grow of the coordinator compiler image `.cache/b/r` through the repo's own growNativeImageV1
// usage: bun grow-compiler-image.ts <filesystemMiB> [--wait-minutes=N]
import{lstatSync,readFileSync,writeFileSync,renameSync}from"node:fs";
import{setTimeout as sleep}from"node:timers/promises";
const F="/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/";
const{growNativeImageV1,createNativeImageDarwinGrowPortV1,nativeImageGrownReceiptV1,nativeImageGrowAdmissionV1}=await import(F+"📈️grow/🟦️.ts");
const{createNativeImageExecRunnerV1}=await import(F+"🔁️detach/🟦️.ts");
const root="/Users/ueli/Documents/semio/.cache/b/r",image=root+"/fixed.dmg",mount=root+"/m",receiptPath=root+"/image.json";
const MiB=1048576,target=Number(process.argv[2])*MiB,waitMin=Number((process.argv.find(a=>a.startsWith("--wait-minutes="))??"--wait-minutes=0").split("=")[1]);
const run=createNativeImageExecRunnerV1({});
import{execFileSync}from"node:child_process";
const own=Number((process.argv.find(a=>a.startsWith("--own-ancestor="))??"--own-ancestor=0").split("=")[1]);
const ancestors=(pid:number):number[]=>{const out:number[]=[];let p=pid;for(let i=0;i<20&&p>1;i++){out.push(p);try{p=Number(execFileSync("ps",["-o","ppid=","-p",String(p)],{encoding:"utf8"}).trim());}catch{break;}}return out;};
const holders=async():Promise<number>=>{let out="";try{out=execFileSync("lsof",["-F","pc","+f","--",mount],{encoding:"utf8",maxBuffer:1<<26,stdio:["ignore","pipe","ignore"]});}catch(e:any){out=e.stdout?.toString()??"";}
 const pids=[...new Set(out.split("\n").filter(l=>/^p[0-9]+$/u.test(l)).map(l=>Number(l.slice(1))).filter(p=>p!==process.pid))];
 let n=0;for(const pid of pids){if(own>0&&ancestors(pid).includes(own)){try{process.kill(pid,"SIGKILL");}catch{}continue;}n++;}
 return n;};
const stamp=()=>new Date().toISOString().slice(11,19);
const receipt=JSON.parse(readFileSync(receiptPath,"utf8"));
const free=(await import("node:fs")).statfsSync(root,{bigint:true}),hostFree=Number(free.bavail*free.bsize);
console.log(stamp(),"current",receipt.filesystemBytes/MiB,"MiB target",target/MiB,"hostFree GiB",(hostFree/2**30).toFixed(1),"admission",nativeImageGrowAdmissionV1({currentBytes:receipt.filesystemBytes,targetBytes:target,hostFreeBytes:hostFree}));
const deadline=Date.now()+waitMin*60000;
for(;;){const n=await holders();if(n===0)break;console.log(stamp(),"holders",n,"waiting");if(Date.now()>deadline){console.log("still held, giving up");process.exit(3);}await sleep(15000);}
const port={...createNativeImageDarwinGrowPortV1({image,cwd:root,mountPoint:mount,run,commandMilliseconds:600000}),holders};
let outcome:any;
for(;;){
 try{outcome=await growNativeImageV1(port,{check:()=>{},progress:(d,t)=>console.log(stamp(),"progress",d+"/"+t),backingBytes:()=>lstatSync(image).size},target);break;}
 catch(e:any){if(e?.name!=="NativeImageGrowBusyV1"||Date.now()>deadline){throw e;}console.log(stamp(),"busy, retrying",String(e.message).slice(0,80));await sleep(2000);}
}
const grown=nativeImageGrownReceiptV1(receipt,target);
const row=lstatSync(image);
console.log(stamp(),"backing",outcome,"lstat size",row.size,"receipt size",(grown as any).size,"ino",row.ino,"receipt ino",receipt.ino);
writeFileSync(receiptPath+".next",JSON.stringify(grown)+"\n");renameSync(receiptPath+".next",receiptPath);
console.log(stamp(),"receipt written",JSON.stringify(grown));
