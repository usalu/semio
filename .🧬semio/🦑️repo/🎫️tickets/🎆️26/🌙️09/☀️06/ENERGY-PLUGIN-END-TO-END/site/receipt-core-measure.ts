/** 📏️ Read-only streaming core, gzip and owned receipt measurement. */
import {createReadStream} from 'node:fs';
import {readFile,stat} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {createGunzip} from 'node:zlib';
import {resolve,basename,join} from 'node:path';
import {pathToFileURL} from 'node:url';

const args=process.argv.slice(2);if(args.length!==8)throw Error('Usage: receipt-core-measure.ts <source-root> <expected-source-digest> <transpile-receipt> <component-receipt> <published-core> <gzip-core> <raw-core-or-dash> <wire-ceiling-bytes>');
const [root,expectedSource,transpilePath,componentPath,corePath,gzipPath,rawPath,ceilingText]=args as [string,string,string,string,string,string,string,string];
if(!/^[a-f0-9]{64}$/.test(expectedSource))throw Error('Invalid expected source digest');
const ceiling=Number(ceilingText);if(!Number.isSafeInteger(ceiling)||ceiling<1)throw Error('Invalid explicit wire ceiling');
const owner=join(resolve(root),'🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin');
const receiptApi=await import(pathToFileURL(join(owner,'🌐️browser-bundle/🏗️materialization/🧾️transpile-receipt/🟦️.ts')).href);
const componentApi=await import(pathToFileURL(join(owner,'🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts')).href);
const component=componentApi.parseComponentReceiptV1(await readFile(componentPath,'utf8'));
const receipt=receiptApi.admitTranspileReceiptV1(JSON.parse(await readFile(transpilePath,'utf8')));
const sha=(x:string|Buffer)=>createHash('sha256').update(x).digest('hex');
if(component.sourceTreeDigest!==expectedSource)throw Error('Component source digest differs from expected cut');
if(component.profile!=='release'||receipt.profile!=='release'||receipt.optimization!=='applied')throw Error('Only a release with applied optimization is accepted');
if(receipt.componentReceiptSha256!==sha(componentApi.encodeComponentReceiptV1(component))||receipt.rawComponentSha256!==component.wasmSha256)throw Error('Component receipt does not bind the browser receipt');
const name=basename(corePath),selected=receiptApi.selectedTranspileCoresV1(receipt).find((x:any)=>x.path===name);
const raw=receipt.transpile.files.find((x:any)=>x.path===name);
if(!selected||!raw)throw Error('Core name absent from receipt');
const optimizePolicy=JSON.parse(await readFile(join(owner,'🌐️browser-bundle/🏗️materialization/🪶️wasm-opt/🧬️schema/🔣️.json'),'utf8'));
const maxCore=optimizePolicy.definitions.Policy.const.maximumOptimizedCoreBytes;
const boundsApi=await import(pathToFileURL(join(owner,'🌐️browser-bundle/🏗️materialization/📏️core-bounds/🟦️.ts')).href);
const maxFunctions=boundsApi.BROWSER_MAXIMUM_CORE_FUNCTIONS_V1;
if(raw.bytes>maxCore)throw Error('Receipt pre-optimization core exceeds Binaryen ceiling');

async function measure(path:string,gzip:boolean){
 const file=createReadStream(path),stream=gzip?file.pipe(createGunzip()):file,iter=stream[Symbol.asyncIterator]();
 const hash=createHash('sha256');let chunk=Buffer.alloc(0),offset=0,total=0;
 async function available(){while(offset===chunk.length){const n=await iter.next();if(n.done)return false;chunk=Buffer.from(n.value);offset=0;}return true}
 async function take(n:number,save=false){const output=save?Buffer.alloc(n):null;let copied=0;while(copied<n){if(!await available())throw Error('Truncated core');const size=Math.min(n-copied,chunk.length-offset),part=chunk.subarray(offset,offset+size);hash.update(part);if(output)part.copy(output,copied);offset+=size;copied+=size;total+=size;if(total>1073741824)throw Error('Decoded core exceeds measurement ceiling');}return output}
 async function byte(end=Infinity){if(total>=end)throw Error('Truncated section field');return (await take(1,true))![0]!}
 async function leb(end=Infinity){let value=0;for(let i=0;i<5;i++){const b=await byte(end);if(i===4&&(b&0xf0)!==0)throw Error('Invalid u32 LEB');value+=(b&127)*2**(7*i);if(!(b&128))return value}throw Error('Invalid u32 LEB')}
 if((await take(8,true))!.toString('hex')!=='0061736d01000000')throw Error('Expected core wasm version 1');
 const sections:any[]=[],seen=new Set<number>();let funcs:number|undefined,codes:number|undefined;
 while(await available()){
  const id=await byte();if(id>13)throw Error('Unknown core section id');if(id!==0&&seen.has(id))throw Error('Duplicate standard section');if(id!==0)seen.add(id);
  const size=await leb(),end=total+size;if(!Number.isSafeInteger(end)||end>1073741824)throw Error('Invalid section extent');
  if(id===3){funcs=await leb(end);if(funcs>maxFunctions)throw Error('Defined function count exceeds policy');for(let i=0;i<funcs;i++)await leb(end);if(total!==end)throw Error('Function section extent mismatch');}
  else if(id===10){codes=await leb(end);if(codes>maxFunctions)throw Error('Code count exceeds policy');for(let i=0;i<codes;i++){const length=await leb(end);if(length>end-total)throw Error('Code body exceeds section');await take(length);}if(total!==end)throw Error('Code section extent mismatch');}
  if(total>end)throw Error('Invalid section boundary');await take(end-total);sections.push({id,bytes:size});if(sections.length>65536)throw Error('Too many sections for bounded measurement');
 }
 if((funcs??0)!==(codes??0))throw Error('Function and code counts differ');
 return {bytes:total,sha256:hash.digest('hex'),sections,definedFunctions:funcs??0};
}
const actual=await measure(corePath,false);
const packed=await measure(gzipPath,true);
const wireBytes=(await stat(gzipPath)).size;
if(actual.sha256!==selected.sha256||actual.bytes!==selected.bytes)throw Error('Published core differs from selected receipt');
if(packed.sha256!==actual.sha256||packed.bytes!==actual.bytes)throw Error('Gzip payload differs from published core');
if(wireBytes>ceiling)throw Error('Gzip core exceeds caller-supplied wire ceiling');
let rawVerification='not supplied';
if(rawPath!=='-'){const measured=await measure(rawPath,false);if(measured.sha256!==raw.sha256||measured.bytes!==raw.bytes)throw Error('Raw transpiled core differs from receipt');boundsApi.requireComponentCoreBoundsV1([{bytes:measured.bytes,functions:measured.definedFunctions}],maxCore);rawVerification='verified'}
console.log(JSON.stringify({profile:receipt.profile,optimization:receipt.optimization,sourceTreeDigest:component.sourceTreeDigest,componentSha256:component.wasmSha256,core:name,preOptimization:{bytes:raw.bytes,sha256:raw.sha256,ceiling:maxCore,verification:rawVerification},published:actual,gzip:{wireBytes,wireCeiling:ceiling,decodedBytes:packed.bytes,decodedSha256:packed.sha256},scope:'Structural section extents and function/code counts only; canonical receipt checks are not a browser or deployment acceptance.'},null,2));
