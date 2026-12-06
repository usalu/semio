const fs = require("node:fs"), path = require("node:path"), { z } = require("zod");
const cases = z.array(z.object({name:z.string(),counts:z.array(z.number().int().nonnegative()).min(1),expected:z.enum(["accept","duplicate","timeout"]),reads:z.number().int().positive()})).parse(JSON.parse(fs.readFileSync(path.join(__dirname,"serve-lease-retry-cases.json"),"utf8")));
for (const row of cases) {
 let result="timeout", reads=0;
 for(let tick=0;tick<=3;tick++){
  const count=row.counts[Math.min(reads++,row.counts.length-1)];
  if(count===1){result="accept";break;}
  if(count>1){result="duplicate";break;}
 }
 if(result!==row.expected||reads!==row.reads)throw Error(row.name);
}
console.log(`${cases.length} independent lease decisions passed`);
