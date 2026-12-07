import {readRustSourceClosureV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import {readFile} from 'node:fs/promises';
import {resolve,dirname} from 'node:path';
const root=process.argv[2];if(!root) throw Error('root required');
const entry='✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/📌️worksheet-pin/🦀️.rs';
const rows=await readRustSourceClosureV1([entry],root,[],async p=>{try{return await readFile(p)}catch(e){if((e as NodeJS.ErrnoException).code==='ENOENT')return null;throw e;}},{manifestDirectory:resolve(root,dirname(entry),'📦️packages/🦀️rust'),generated:()=>{}});
console.log(JSON.stringify(rows.map(r=>r.path)));
