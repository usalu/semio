/** 📦 Composes bounded selected-closure wall proof over isolated R342. */
import assert from 'node:assert/strict';import {createHash} from 'node:crypto';import {existsSync,readFileSync} from 'node:fs';import {dirname,relative,resolve} from 'node:path';
import {updates as base} from './ifc-standalone-r342-portable.ts';import {railOwnerPath,railWorkerPath} from './ifc4-rail-depth-transport.ts';import {app,prototype} from './ifc4-rail-depth-client-candidate.ts';import {standaloneReleaseCommand} from './ifc-standalone-release-command.ts';
const hash=(s:string|Buffer)=>createHash('sha256').update(s).digest('hex'),proof=resolve(dirname(railOwnerPath),'wall-quantity-depth.ts'),scanner=resolve(dirname(railOwnerPath),'wall-large-source.ts');
assert.equal(hash(readFileSync(resolve(import.meta.dirname,'ifc-standalone-r342-portable.ts'))),'dea0977f16f26bdf649d234faf63e6f4af2c6472b4fa3deb5e060a29165f6d75');assert.equal(existsSync(scanner),false);
let scan=readFileSync(resolve(import.meta.dirname,'ifc4-rail-large-scan.ts'),'utf8');assert.equal(hash(scan),'a3a6bcc9238fd6ee8037a09130a5710467503a51db04fe144051ad3d40c121fb');
const pattern=/^(import[^\n]*? from )'([.][^']+)';/gmu;assert.equal([...scan.matchAll(pattern)].length,4);scan=scan.replace(pattern,(_line,prefix,specifier)=>{const path=relative(dirname(scanner),resolve(import.meta.dirname,specifier)).replaceAll('\\','/');return prefix+JSON.stringify(path.startsWith('.')?path:'./'+path)+';';});
export const updates=new Map(base);let text=updates.get(proof);assert.ok(text);const replace=(a:string,b:string)=>{assert.equal(text!.split(a).length,2,a);text=text!.replace(a,()=>b);};
text='import {scanLargeRailSource} from "./wall-large-source.ts";\n'+text;
const start=text.indexOf('async function scanSource('),end=text.indexOf('async function prove(',start);assert.ok(start>0&&end>start);text=text.slice(0,start)+text.slice(end);
replace('async function prove(source:string,product:bigint,control:Control,records:Map<bigint,Scanned>){','async function prove(source:string,product:bigint,control:Control,records:Map<bigint,Scanned>,model:ReturnType<typeof decodeIfc4>){');
replace('const model=decodeIfc4(source),rows=model.entities;if(rows.length<1||rows.length>4096)fail();','const rows=model.entities;if(rows.length<1||rows.length>32768)fail();');
replace('source.length>100000','source.length>2097152');
replace('const records=await scanSource(source,control),proof=await prove(source,product,control,records),next=', 'const scan=await scanLargeRailSource(source,product,control),records=scan.records,proof=await prove(source,product,control,records,scan.model),next=');
updates.set(proof,text);updates.set(scanner,scan);let owner=updates.get(railOwnerPath);assert.ok(owner);assert.equal(owner.split('this.#source.length<=100000').length,2);owner=owner.replace('this.#source.length<=100000','this.#source.length<=2097152');updates.set(railOwnerPath,owner);
export {railWorkerPath};export const plan=[...updates].map(([file,text])=>({file:relative(process.cwd(),file),before:existsSync(file)?hash(readFileSync(file)):null,after:hash(text),bytes:Buffer.byteLength(text)}));
if(import.meta.main)await standaloneReleaseCommand({app,html:resolve(prototype,'index.html'),build:resolve(prototype,'build.ts'),scope:'ifc-r342-bounded-large-wall',updates,plan,planFile:'ifc-standalone-r9343-plan.json'});
