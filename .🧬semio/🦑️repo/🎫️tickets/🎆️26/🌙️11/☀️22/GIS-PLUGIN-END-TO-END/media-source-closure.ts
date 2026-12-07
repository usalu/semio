import {readRustSourceClosureV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import {readFile} from 'node:fs/promises';
import {resolve,dirname} from 'node:path';
const root=process.cwd(),entry='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/📥️original-media/🦀️.rs';
const rows=await readRustSourceClosureV1([entry],root,process.argv.includes("--tests")?["test"]:[],async p=>{try{return await readFile(p)}catch(e){if((e as NodeJS.ErrnoException).code==='ENOENT')return null;throw e;}},{manifestDirectory:resolve(root,dirname(entry)),generated:()=>{}});
console.log(JSON.stringify(rows.map(r=>({path:r.path,sha256:r.digest}))));
