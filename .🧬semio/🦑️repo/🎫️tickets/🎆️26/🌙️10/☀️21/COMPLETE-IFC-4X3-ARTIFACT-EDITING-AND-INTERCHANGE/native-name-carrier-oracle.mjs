import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
const v=JSON.parse(await readFile(new URL("./native-name-carrier-cases.json",import.meta.url),"utf8"));
const owner={}, revision=Array(32).fill(v.revisionByte);
for(const row of v.cases){let source=owner, bytes=revision.slice(), instance=v.instance, entity=v.entity, retired=false, cancelled=false;
 if(row.id==="revision-last-byte") bytes[31]^=1;
 if(row.id==="instance") instance++;
 if(row.id==="entity") entity++;
 if(row.id==="distinct-owner") source={};
 if(row.id==="retired") retired=true;
 if(row.id==="cancelled") cancelled=true;
 assert.equal(!retired&&!cancelled&&source===owner&&bytes.every((x,i)=>x===revision[i])&&instance===v.instance&&entity===v.entity,row.accept,row.id);
}
console.log(`${v.cases.length} independent custody cases passed`);
