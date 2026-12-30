import {readFile} from 'node:fs/promises';
import {Database} from 'bun:sqlite';
const file=new URL('./🗑️generated/pr/tree/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🧫️fixtures/🧫️published-reload/🔣️.json',import.meta.url);
const json=await readFile(file,'utf8');const db=new Database(':memory:');
const row=db.query(`SELECT json_extract(?, '$.retainedSelection.parentCodec') AS codec,
 json_extract(?, '$.retainedSelection.matchOrdinal') AS ordinal,
 json_extract(?, '$.retainedSelection.matchMutationId') AS identity,
 (SELECT sum(value) FROM json_each(?, '$.gestures')) AS items,
 json_extract(?, '$.reloaded') AS reloaded`).get(json,json,json,json,json) as {codec:string,ordinal:number,identity:number,items:number,reloaded:number};
if(row.codec!=='opBinary'||row.ordinal!==1||row.identity!==1||row.items!==row.reloaded)throw Error('retained selection fixture mismatch');
console.log(JSON.stringify({oracle:'SQLite',...row}));
