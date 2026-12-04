import {join} from 'node:path';import {pathToFileURL} from 'node:url';
const stage=process.env.SEMIO_FAST_SOURCE,root=process.env.SEMIO_FAST_AUTHORITY,base=join(stage,'🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build');
const load=p=>import(pathToFileURL(join(base,p)).href);
console.log('loading scheduler client');
const {resolveRemoteExecutionEndpointV1,resolveRemoteExecutionSchedulerV1}=await load('🌐️remote-execution/🧭️endpoint/🟦️.ts');
const {fleetHeadersV1}=await load('🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts');
const endpoint=resolveRemoteExecutionEndpointV1({root,environment:{}});if(endpoint?.endpointFrom!=='fleet-facts')throw Error('actual fleet endpoint required');
console.log('resolving scheduler');const scheduler=await resolveRemoteExecutionSchedulerV1({root,environment:{}},endpoint.endpoint);if(!scheduler)throw Error('scheduler unavailable');
console.log(JSON.stringify({schedulerSource:scheduler.schedulerFrom}));
const url=scheduler.url+'/status';const response=await fetch(url,{headers:fleetHeadersV1(root,'submit','execution','GET',url),signal:AbortSignal.timeout(5000)});if(!response.ok)throw Error('status '+response.status);
const report=await response.json();const rows=(report.workers??report.server?.workers??[]);
console.log(JSON.stringify({windows:rows.map(row=>({origin:row.origin,name:row.name,host:row.host,os:row.properties?.find(p=>p.name==='OSFamily')?.value,slots:row.concurrency,sandbox:row.sandbox,confinement:row.confinement,network:row.network,running:row.running,draining:row.draining===true,checkoutTest:row.properties.some(p=>p.name==='semio-checkout-test'&&p.value==='1'),commands:row.properties.filter(p=>p.name.startsWith('semio-command-')||p.name==='semio-offload-format')}))}));
try{const url=scheduler.url+'/v1/fleet/load';const r=await fetch(url,{headers:fleetHeadersV1(root,'submit','execution','GET',url),signal:AbortSignal.timeout(5000)});if(!r.ok)throw Error('load status '+r.status);const body=await r.json();const rows=(body.machines??[]).filter(row=>row.origin==='g1-m05');console.log(JSON.stringify({fleetLoad:rows.map(({origin,platform,worker,ageSeconds,headroom,pressure})=>({origin,platform,worker,ageSeconds,headroom,pressure}))}));}catch(e){console.log(JSON.stringify({fleetLoad:null,detail:e.message}));}
