import {join} from "node:path";
import {readFileSync} from "node:fs";
const [source,store]=process.argv.slice(2);
const {readDevice}=await import(join(process.cwd(),source,"🔌️shelly","🟦️.ts"));
const {outlets}=JSON.parse(readFileSync(join(store,"v1","fleet","power","inventory.json"),"utf8"));
let total=0;
for(const {id} of outlets.filter(o=>o.channel===0)){
 const group=outlets.filter(o=>o.id===id).map(o=>({...o,name:o.name??undefined,password:""}));
 const rows=await readDevice(group,AbortSignal.timeout(8000));
 if(rows.size!==group.length)throw Error("missing channel");
 total+=rows.size;
 console.log(id,rows.size,Array.from(rows.values(),r=>r.on));
}
if(total!==22)throw Error("incomplete inventory");
