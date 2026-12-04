import {join} from 'node:path';import {pathToFileURL} from 'node:url';
const stage=process.env.SEMIO_FAST_SOURCE,root=process.env.SEMIO_FAST_AUTHORITY,base=join(stage,'🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build');
const {fleetCheckoutReplicaV1}=await import(pathToFileURL(join(base,'🌐️remote-execution/🚀️offload/🔬️checkout-test/🧭️replica/🟦️.ts')).href);
console.log('starting official checkout replica gate');
try{const replica=fleetCheckoutReplicaV1(root);if(!replica){console.log(JSON.stringify({peers:null,reason:'no fleet replica'}));process.exit(2)}const peers=await replica.peers('win32-x64',AbortSignal.timeout(8000));console.log(JSON.stringify({peers}));}catch(e){console.log(JSON.stringify({peers:null,reason:e.message}));}
