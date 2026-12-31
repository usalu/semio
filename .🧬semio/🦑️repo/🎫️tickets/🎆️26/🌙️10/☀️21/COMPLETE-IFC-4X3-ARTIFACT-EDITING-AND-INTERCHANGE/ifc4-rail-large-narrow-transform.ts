/** 🧩 Applies bounded selected-closure wall scanning to a supplied virtual source map. */
import assert from 'node:assert/strict';import {createHash} from 'node:crypto';import {existsSync,readFileSync} from 'node:fs';import {dirname,relative,resolve} from 'node:path';import {railOwnerPath} from './ifc4-rail-depth-transport.ts';
const hash=(s:string|Buffer)=>createHash('sha256').update(s).digest('hex'),proof=resolve(dirname(railOwnerPath),'wall-quantity-depth.ts'),scanner=resolve(dirname(railOwnerPath),'wall-large-source.ts');
/** 🎛️ Preserves the supplied quantity logic and R341 source fence. */
export function narrowLargeRailUpdates(base:ReadonlyMap<string,string>):Map<string,string>{
assert.equal(existsSync(scanner),false);
let scan=readFileSync(resolve(import.meta.dirname,'ifc4-rail-large-narrow-scan.ts'),'utf8');assert.equal(hash(scan),'5bb3e56095992bf962e2bb09631f873985c984fcbef5a8ba3c69cb963cbd9ec3');
const pattern=/^(import[^\n]*? from )'([.][^']+)';/gmu;assert.equal([...scan.matchAll(pattern)].length,4);scan=scan.replace(pattern,(_line,prefix,specifier)=>{const path=relative(dirname(scanner),resolve(import.meta.dirname,specifier)).replaceAll('\\','/');return prefix+JSON.stringify(path.startsWith('.')?path:'./'+path)+';';});
const updates=new Map(base);let text=updates.get(proof);assert.ok(text);const replace=(a:string,b:string)=>{assert.equal(text!.split(a).length,2,a);text=text!.replace(a,()=>b);};
text='import {scanLargeRailSource} from "./wall-large-source.ts";\n'+text;
const start=text.indexOf('async function scanSource('),end=text.indexOf('async function prove(',start);assert.ok(start>0&&end>start);text=text.slice(0,start)+text.slice(end);
replace('async function prove(source:string,product:bigint,control:Control,records:Map<bigint,Scanned>){','async function prove(source:string,product:bigint,control:Control,records:Map<bigint,Scanned>,model:ReturnType<typeof decodeIfc4>){');
replace('const model=decodeIfc4(source),rows=model.entities;if(rows.length<1||rows.length>4096)fail();','const rows=model.entities;if(rows.length<1||rows.length>32768)fail();');
replace('source.length>100000','source.length>2097152');
replace('const records=await scanSource(source,control),proof=await prove(source,product,control,records),next=', 'const scan=await scanLargeRailSource(source,product,control),records=scan.records,proof=await prove(source,product,control,records,scan.model),next=');
updates.set(proof,text);updates.set(scanner,scan);let owner=updates.get(railOwnerPath);assert.ok(owner);assert.equal(owner.split('this.#source.length<=100000').length,2);owner=owner.replace('this.#source.length<=100000','this.#source.length<=2097152');updates.set(railOwnerPath,owner);
return updates;
}
