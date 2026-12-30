import { readdir, readFile } from 'node:fs/promises';
import { join } from 'node:path';
const skip=new Set(['node_modules','.git','.cache','.nx','target','🗑️generated']);
async function scan(dir){for(const item of await readdir(dir,{withFileTypes:true}).catch(()=>[])){const p=join(dir,item.name);if(item.isDirectory()){if(!skip.has(item.name))await scan(p)}else if(/\.(rs|ts|toml|json|mjs|js)$/.test(item.name)){const text=await readFile(p,'utf8').catch(()=> '');if(text.includes('🔍️inspection/🖼️thumbnail'))console.log(p)}}}
await scan(process.cwd());
