import {readdir} from 'node:fs/promises';
import {join} from 'node:path';
import {confinedOutput} from './registry-output.mjs';

export async function catalogOutputV1(args,generated){
 const options=args.filter(arg=>arg.startsWith('--output='));
 if(args.includes('--output')||options.length>1||options.some(arg=>arg.length===9))throw Error('One nonempty --output=<directory> is required');
 if(!options.length)return;
 const target=await confinedOutput(generated,options[0].slice(9));
 async function check(directory){
  let entries;try{entries=await readdir(directory,{withFileTypes:true});}catch(error){if(error.code==='ENOENT')return;throw error;}
  for(const entry of entries){if(entry.isSymbolicLink())throw Error('Catalog output must not contain symbolic links');if(entry.isDirectory())await check(join(directory,entry.name));}
 }
 await check(target);return target;
}
