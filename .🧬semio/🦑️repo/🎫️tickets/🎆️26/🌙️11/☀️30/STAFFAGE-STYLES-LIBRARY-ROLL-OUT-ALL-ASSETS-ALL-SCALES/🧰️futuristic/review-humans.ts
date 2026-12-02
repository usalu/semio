/** 🖼️ Review the claimed human figures in rest, pose and motion. */
import { join } from "node:path";
import { readFileSync,writeFileSync,mkdirSync } from "node:fs";
const ticket=join(import.meta.dirname,"..");
const chunk=process.argv[2];
if (!chunk) throw Error("missing chunk id");
const generated=join(ticket,"🗑️generated","futuristic","review-"+chunk);
mkdirSync(generated,{recursive:true});
const queue=JSON.parse(readFileSync(join(ticket,"🗂️queue.json"),"utf8"));
for (const path of queue.chunks.find((entry:any)=>entry.id===chunk).assets) {
 const slug=path.split("/").at(-1);
 if(process.argv[3] && slug!==process.argv[3])continue;
 const asset=JSON.parse(readFileSync(join("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog",path,"🔣️.json"),"utf8")).asset;
 for(const scale of [50,100,200,500]){
 const previous = Bun.file(join(generated,slug+"-"+scale+".txt"));
 if (!process.argv[3] && await previous.exists() && (await previous.text()).includes("written "))continue;
 const args=["--asset",slug,"--scale",String(scale),"--row","180","--px-per-mm","4"];
 if(scale===100)args.push("--clip",asset.presentation.defaultClip,"--t","0.35");
 const volumeOnly=asset.representations[String(scale)]?.status!=="authored";
 const inspect=join(import.meta.dirname,volumeOnly?"volume-only-check.ts":"🔭️look-c.ts");
 const task=Bun.spawn([process.execPath,inspect,...args],{stdout:"pipe",stderr:"pipe"});
 let [out,err,code]=await Promise.all([new Response(task.stdout).text(),new Response(task.stderr).text(),task.exited]);
 if(!code && volumeOnly){
  const mesh=out.trim().split("\n").at(-1)!;
  const card=Bun.spawn(["repo","tools","exec","--light","python","--","-B",join(import.meta.dirname,"volume-card.py"),mesh],{stdout:"pipe",stderr:"pipe"});
  const [img,message,result]=await Promise.all([new Response(card.stdout).text(),new Response(card.stderr).text(),card.exited]);
  out+=img;err+=message;code=result;
 }
 writeFileSync(join(generated,slug+"-"+scale+".txt"),out+err);
 if(code)throw Error(slug+" "+scale+": "+err);
 console.log(slug,scale,out.split("\n").filter(l=>l.includes("deviation")).join(" / "));
 }
}
