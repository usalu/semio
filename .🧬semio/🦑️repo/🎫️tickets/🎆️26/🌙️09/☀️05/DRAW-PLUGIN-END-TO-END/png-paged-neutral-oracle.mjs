import {createRequire} from 'node:module';
import {writeFile} from 'node:fs/promises';
import {resolve,dirname,join} from 'node:path';
const sharp=createRequire(resolve('package.json'))('sharp');
const input=Buffer.from([1,2,3,255,255,0,7,128,0,255,8,1,13,35,57,79,240,200,160,120,23,45,67,89]);
const images=[];for(const progressive of [false,true]){const data=await sharp(input,{raw:{width:3,height:2,channels:4}}).png({progressive}).toBuffer();const rgba=await sharp(data).ensureAlpha().raw().toBuffer();images.push({name:progressive?'adam7':'ordinary',bytes:[...data],rgba:[...rgba]});}
await writeFile(join(import.meta.dir,'png-paged-neutral.json'),JSON.stringify({width:3,height:2,images},null,2)+'\n');
