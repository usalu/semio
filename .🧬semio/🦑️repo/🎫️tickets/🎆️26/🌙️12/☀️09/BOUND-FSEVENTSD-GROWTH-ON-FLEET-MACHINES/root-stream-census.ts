/** 📊️ Counts the events one recursive watch of the worktree root receives in N seconds, by subtree (what git fsmonitor or GitKraken sees). Usage: bun root-stream-census.ts <root> <seconds> <out.json> */
import {watch} from "node:fs";
import {writeFileSync} from "node:fs";
const [root,seconds,out]=process.argv.slice(2) as [string,string,string];
const counts=new Map<string,number>();let total=0;
const bucket=(p:string):string=>{const s=p.split("/");if(s[0]===".cache"&&s[1]==="b")return s.slice(0,5).join("/");if(s[0]===".🧬semio")return s.includes("🗑️generated")?"tickets/🗑️generated":s.slice(0,3).join("/");return s.slice(0,2).join("/");};
const w=watch(root,{recursive:true},(_k,name)=>{if(name==null)return;total++;const b=bucket(String(name));counts.set(b,(counts.get(b)??0)+1);});
setTimeout(()=>{w.close();const rows=[...counts].sort((a,b)=>b[1]-a[1]);writeFileSync(out,JSON.stringify({root,seconds:Number(seconds),total,perSecond:total/Number(seconds),rows:rows.slice(0,60)},null,1));process.exit(0);},Number(seconds)*1000);
