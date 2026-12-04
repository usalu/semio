import {join} from 'node:path';import {pathToFileURL} from 'node:url';import {readFile} from 'node:fs/promises';import {createHash} from 'node:crypto';
const stage=process.env.SEMIO_FAST_SOURCE,root=process.env.SEMIO_FAST_AUTHORITY,lib='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library',build=lib+'/🏗️build';
const {captureNxAuthorizerSourcesV1,nxAuthorizerCapturedBytesV1}=await import(pathToFileURL(join(stage,lib,'⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts')).href);
const entries=['🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts','🌐️remote-execution/🧭️endpoint/🟦️.ts','🌐️remote-execution/📡️wire/🚪️grpc/🟦️.ts','🌐️remote-execution/🚀️offload/🔬️checkout-test/🧭️replica/🟦️.ts','🌐️remote-execution/🚀️offload/🟦️.ts'];
const hash=b=>createHash('sha256').update(b).digest('hex'),all=new Map;
for(const entry of entries){console.log(JSON.stringify({capture:entry}));const cap=await captureNxAuthorizerSourcesV1(stage,build+'/'+entry,AbortSignal.timeout(20000),{installed:true});for(const [name,bytes] of nxAuthorizerCapturedBytesV1(cap))all.set(name,hash(bytes));}
let matched=0;const changed=[],unreadable=[];for(const [path,digest] of all){if(path.startsWith('node_modules/'))continue;try{if(hash(await readFile(join(root,path)))===digest)matched++;else changed.push(path)}catch{unreadable.push(path)}}
console.log(JSON.stringify({files:all.size,matched,changed,unreadable}));
