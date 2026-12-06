import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
const root=process.cwd(),build="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build",load=p=>import(pathToFileURL(resolve(root,build,p)).href);
const {resolveRemoteExecutionEndpointV1,resolveRemoteExecutionSchedulerV1}=await load("🌐️remote-execution/🧭️endpoint/🟦️.ts"),{remoteCacheFetchV1}=await load("🌐️remote-cache/🛰️fleet/🟦️.ts");
const environment={...process.env,SEMIO_WORKSPACE_ROOT:root},published=resolveRemoteExecutionEndpointV1({root,environment}),scheduler=await resolveRemoteExecutionSchedulerV1({root,environment},published.endpoint);
const url=new URL("status",scheduler.url.replace(/\/?$/,"/")),call=remoteCacheFetchV1(environment,{root,audience:"execution",roleOf:()=>"submit"});
const response=await call(url.href,{signal:AbortSignal.timeout(5000)}); if(!response.ok)throw Error(String(response.status));
const body=await response.json();console.log(JSON.stringify({top:Object.keys(body),workers:body.workers?.map(row=>({keys:Object.keys(row),origin:row.origin,concurrency:row.concurrency,running:row.running,platform:row.properties?.filter(x=>["OSFamily","Arch","semio-pin"].includes(x.name))}))}));
