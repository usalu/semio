/** 📦️ Writes the decisions of a plan in one append through the blocker store of the repo, under its own lock. Usage: blockers-batch.ts <root> <plan.json> [--write] */
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {Blockers,Store} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🚧️blockers/🗄️store/🟦️.ts";
const [root,file,mode]=process.argv.slice(2),origin="g1-server",ticket="26/12/27/EVERY-WORKER-READY-AND-SELF-HEALING",book=new Blockers(root!,origin),before=book.list({} as never,Date.now()),state=new Map(before.blockers.map(row=>[row.id,row]));
const plan=(JSON.parse(readFileSync(file!,"utf8")) as {id:string;decision:string;note:string;main?:string}[]).filter(row=>state.get(row.id)?.status==="open"&&(row.main===undefined||state.has(row.main)));
const at=Date.now(),store=new Store(join(book.directory,`${origin}.jsonl`)),first=(store.replay()?.at(-1)?.sequence??0)+1;
const inputs=plan.map((row,index)=>{const kind=row.decision==="resolve"?"blocker.resolve":"blocker.triage",stamp={at,origin,agent:"worker-readiness",blocker:row.id};return {id:`${kind}:${origin}-${first+index}`,kind,data:JSON.stringify(row.decision==="resolve"?{...stamp,resolution:row.note,ticket}:{...stamp,decision:row.decision,...row.decision==="accepted"?{priority:"p1"}:{},...row.main===undefined?{}:{duplicateOf:row.main},ticket,note:row.note})};});
const count=(rows:readonly {status:string}[])=>rows.reduce<Record<string,number>>((sum,row)=>({...sum,[row.status]:(sum[row.status]??0)+1}),{});
console.log("before",count(before.blockers),"warnings",before.warnings.length,"events",inputs.length,"bytes",inputs.reduce((sum,row)=>sum+row.data.length,0));
if(mode==="--write"){store.append(inputs);const after=book.list({} as never,Date.now());console.log("after",count(after.blockers),"warnings",after.warnings.length);const wrong=plan.filter(row=>after.blockers.find(item=>item.id===row.id)?.status!==(row.decision==="resolve"?"resolved":row.decision));console.log("not as decided",wrong.length,wrong.slice(0,5).map(row=>row.id));}
