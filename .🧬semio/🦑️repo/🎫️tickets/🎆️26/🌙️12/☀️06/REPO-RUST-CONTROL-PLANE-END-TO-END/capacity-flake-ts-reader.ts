import {readGrants} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";
import {readFileSync} from "node:fs";
const policy=JSON.parse(readFileSync("/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json","utf8")).hostCapacity;
const directory=process.argv[2]!;
for(let i=0;i<Number(process.argv[3]??10);i++){
 const rows=readGrants(directory,Date.now(),policy);
 console.log(i,rows.length,JSON.stringify(rows.map(r=>({id:r.id,pid:r.pid,foreign:(r as any).foreign}))));
 await new Promise(r=>setTimeout(r,500));
}
