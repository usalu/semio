/** 🧫️ Writes the test fixture of the g1-m10 burst of 27 December from the journals (read only): which of the files it published replaced a current, a days old or a newer unseen version, with shortened paths and no content. Arguments: the folder of `📇️journal-index`, the reference list, the output file. */
import {readFileSync,writeFileSync} from "node:fs";
import {basename,join} from "node:path";

const [module,reference,output]=process.argv.slice(2) as [string,string,string];
const {journalIndexV1}=await import(join(module,"📇️journal-index","🟦️.ts"));
const index=journalIndexV1("/Users/Shared/semio-store",{horizonMs:Number.MAX_SAFE_INTEGER});
await index.refresh();
const from=new Date(2026,11,27,4,0).getTime(),to=new Date(2026,11,27,4,42).getTime(),ms=(hlc:string)=>Number(hlc.slice(0,13));
const rows=readFileSync(reference,"utf8").trim().split("\n").slice(1).map(line=>line.split("\t")).map(cells=>({path:cells[0]!,hlc:cells[6]!,added:Number(cells[8]),missing:Number(cells[9])}));
const current:string[]=[],old:[string,number][]=[],stale:[string,number,number,number][]=[];
const again:string[]=[],operations=new Map<string,number>();
let puts=0,files=0;
for(const path of index.paths(from).sort()){
 const history=index.history(path);
 let seen:string|undefined;
 for(const [at,put] of history.entries()){
  if(put.origin!=="g1-m10"||ms(put.hlc)<from||ms(put.hlc)>=to)continue;
  puts++;operations.set(put.operation,(operations.get(put.operation)??0)+1);
  if(seen){again.push(seen);continue;}
  const prior=history[at-1],name=seen=`${++files}/${basename(path)}`,row=rows.find(found=>found.path===path),gap=prior?Math.round((ms(put.hlc)-ms(prior.hlc))/1000):0;
  if(put.operation==="put"&&prior?.operation==="put"&&put.base!==prior.sha256&&put.sha256!==prior.sha256){
   if(!row)throw Error(`outdated base without a reference row: ${path}`);
   stale.push([name,row.added,row.missing,gap]);
  }else if(row||gap>=86_400)old.push([name,gap]);
  else current.push(name);
 }
}
writeFileSync(output,JSON.stringify({comment:"EN: the burst of g1-m10 on 27 December, paths shortened, contents synthesized by the players. current: written on the version that was current; old: the same, but that version is days old; stale [name, lines the other version added, of these still missing, seconds since it]; again: files published a second time, on the own version. DE: der Schwall von g1-m10 am 27. Dezember, Pfade gekürzt, Inhalte von den Spielern erzeugt.",origin:"g1-m10",puts,files,stale,old,current,again})+"\n");
console.log(Object.fromEntries(operations),files,puts,stale.length,old.length,current.length,stale.reduce((n,row)=>n+row[2],0));
