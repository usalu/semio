import {existsSync,mkdirSync,readFileSync,writeFileSync,readdirSync} from "node:fs";
import {join} from "node:path";
const [S,O]=process.argv.slice(2) as [string,string];
const {publishGroupV1}=await import(join(O,"🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🧩️change-group/🟦️.ts"));
const a=join(S,"a"),b=join(S,"b"),dir=join(S,"store/v1/origins/scratch-a/segments");
const events=()=>readdirSync(dir).flatMap(f=>readFileSync(join(dir,f),"utf8").split("\n").filter(Boolean).map(l=>JSON.parse(l)));
mkdirSync(join(a,"noise"),{recursive:true});let n=0;const noise=setInterval(()=>writeFileSync(join(a,"noise",`${n%40}.txt`),String(n++)),70);
const rows:{size:number;split:boolean;visible:number;partial:boolean}[]=[];
for(let round=0;round<30;round++){
 const size=round%3===0?3:round%3===1?25:120,paths=Array.from({length:size},(_,i)=>`h${process.env.GAP}-${round}/f${i}.ts`);
 const start=Date.now();
 {for(const path of paths){mkdirSync(join(a,path,".."),{recursive:true});writeFileSync(join(a,path),`export const v=${round};\n`);await Bun.sleep(Number(process.env.GAP??0));}}
 let partial=false,seen=0;
 while(true){seen=paths.filter(path=>existsSync(join(b,path))).length;if(seen===size)break;if(seen>0)partial=true;if(Date.now()-start>60_000)break;await Bun.sleep(5);}
 const sizes=events().filter(e=>e.path.startsWith(`h${process.env.GAP}-${round}/`)).map(e=>e.set?.id);
 rows.push({size,split:new Set(sizes).size!==1||sizes.length!==size||sizes[0]===undefined,visible:Date.now()-start,partial});
}
clearInterval(noise);
const sorted=rows.map(r=>r.visible).sort((x,y)=>x-y);
console.log(JSON.stringify({groups:rows.length,split:rows.filter(r=>r.split).length,partialSeen:rows.filter(r=>r.partial).length,arrived:rows.length,visibleMs:{p50:sorted[15],p90:sorted[27],max:sorted[29]},splitSizes:rows.filter(r=>r.split).map(r=>r.size)}));
