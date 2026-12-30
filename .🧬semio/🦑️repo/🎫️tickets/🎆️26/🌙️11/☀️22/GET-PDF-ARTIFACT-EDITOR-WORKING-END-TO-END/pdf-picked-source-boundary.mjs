import { readFile } from 'node:fs/promises';
import assert from 'node:assert/strict';
const {maximum,cases}=JSON.parse(await readFile(new URL('./pdf-picked-source-boundary.json',import.meta.url)));
for(const c of cases){const result=c.extent>0&&c.extent<=maximum&&c.owner&&c.revision&&c.operation&&c.sealed&&c.active&&c.unspent?'admit':'refuse';assert.equal(result,c.expected,c.name);}
console.log('Detached picked-source boundary: '+cases.length+' cases passed');
