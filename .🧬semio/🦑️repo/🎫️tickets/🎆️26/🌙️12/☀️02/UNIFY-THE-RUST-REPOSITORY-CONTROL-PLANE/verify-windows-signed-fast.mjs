import {join} from 'node:path';
import {pathToFileURL} from 'node:url';
import {execFile} from 'node:child_process';
import {promisify} from 'node:util';
const stage=process.env.SEMIO_FAST_SOURCE,root=process.env.SEMIO_FAST_AUTHORITY;
const base=join(stage,'🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build');
const load=p=>import(pathToFileURL(join(base,p)).href);
console.log(JSON.stringify({phase:'loading-staged-client'}));
const {loadFleetSignerV1,fleetHeadersV1}=await load('🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts');
const {resolveRemoteExecutionEndpointV1}=await load('🌐️remote-execution/🧭️endpoint/🟦️.ts');
const {connectGrpcV1}=await load('🌐️remote-execution/📡️wire/🚪️grpc/🟦️.ts');
console.log(JSON.stringify({phase:'local-authority'}));
const signed=loadFleetSignerV1(root,'submit')!==undefined;
const endpoint=resolveRemoteExecutionEndpointV1({root,environment:{}});
console.log(JSON.stringify({signed,endpointSource:endpoint?.endpointFrom??null}));
if(!signed||endpoint?.endpointFrom!=='fleet-facts')process.exit(2);
const client=connectGrpcV1(endpoint.endpoint,{sign:(method,content)=>fleetHeadersV1(root,'submit','execution','POST',`http://x/${method}`,content)});
try {const caps=await client.unary('build.bazel.remote.execution.v2.Capabilities/GetCapabilities',{},{timeoutMilliseconds:5000});console.log(JSON.stringify({signedCapabilities:true,executionAdvertised:caps.execution_capabilities?.exec_enabled===true}));}
catch(e){console.log(JSON.stringify({signedCapabilities:false,status:e.code??null,detail:e.message}));}
finally{client.close();}
const executable=process.env.SEMIO_FAST_REPO;
if(executable){try{const {stdout}=await promisify(execFile)(executable,['remote-execution','status','--lang=en'],{cwd:root,timeout:10000,maxBuffer:2**20});const report=JSON.parse(stdout);if(report.resolution?.endpointFrom!=='fleet-facts')throw Error('wrong endpoint source');const rows=(report.server?.workers??[]).filter(row=>row.properties.some(p=>p.name==='OSFamily'&&p.value==='windows'));console.log(JSON.stringify({schedulerWindowsWorkers:rows.map(row=>({origin:row.origin,slots:row.concurrency,running:row.running,draining:row.draining===true,checkoutTest:row.properties.some(p=>p.name==='semio-checkout-test'&&p.value==='1')}))}));}catch(e){console.log(JSON.stringify({schedulerWindowsWorkers:null,detail:e.message}));}}
