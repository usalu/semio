import {join} from 'node:path';import {pathToFileURL} from 'node:url';import {mkdirSync,writeFileSync,readFileSync} from 'node:fs';import {createHash} from 'node:crypto';
const stage=process.env.SEMIO_FAST_SOURCE,authority=process.env.SEMIO_FAST_AUTHORITY,area=process.env.SEMIO_FAST_ARTIFACT;
const module=join(stage,'🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🟦️.ts');
const {offloadCommandV1}=await import(pathToFileURL(module).href);mkdirSync(area,{recursive:true});
const input=join(area,'empty.wasm'),output=join(area,'optimized.wasm');writeFileSync(input,Buffer.from([0,97,115,109,1,0,0,0]));
const environment={...process.env,SEMIO_WORKSPACE_ROOT:authority,SEMIO_MACHINE_STATE_DIRECTORY:undefined};
console.log(JSON.stringify({phase:'actual-command-offload',tool:'wasm-opt',inputBytes:8}));
const result=await offloadCommandV1({root:area,environment,label:'bounded-empty-wasm-probe',key:null,tool:{name:'wasm-opt',digest:'fa49ec32a92b72b368b66f8f19d84e9adffeef002449e6a07cd95a3ed2612b41'},arguments:['@root/in/empty.wasm','-o','@root/out/empty.wasm'],inputs:new Map([['in/empty.wasm',input]]),outputs:new Map([['out/empty.wasm',output]]),seconds:30,predictedMilliseconds:1000,signal:AbortSignal.timeout(25000),onStage:stage=>console.log(JSON.stringify({phase:stage}))});
console.log(JSON.stringify({kind:result.kind,reason:result.reason??null,detail:result.detail??null,origin:result.origin??null,status:result.status??null,cached:result.cached??null,output:result.kind==='done'&&result.status===0?{bytes:readFileSync(output).length,sha256:createHash('sha256').update(readFileSync(output)).digest('hex')}:null}));
