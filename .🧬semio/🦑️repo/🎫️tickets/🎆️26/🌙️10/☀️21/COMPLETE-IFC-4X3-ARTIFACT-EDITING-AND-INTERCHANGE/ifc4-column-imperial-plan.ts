/** 📋 Prints guarded source identities for the column-only candidate. */
import {createHash} from 'node:crypto';import {existsSync,readFileSync} from 'node:fs';import {relative} from 'node:path';import {updates} from './ifc4-column-imperial-overlay.ts';
const hash=(v:string|Buffer)=>createHash('sha256').update(v).digest('hex'),files=[...updates].map(([file,text])=>({file:relative(process.cwd(),file),before:existsSync(file)?hash(readFileSync(file)):null,after:hash(text),bytes:Buffer.byteLength(text)}));console.log(JSON.stringify({version:1,files}));
