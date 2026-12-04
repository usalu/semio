import {readdir,readFile} from "node:fs/promises";
import {join} from "node:path";
import {pathToFileURL} from "node:url";

const source=process.argv[2]!;
const {hostEndpointsV1,requestHostStatusV1}=await import(pathToFileURL(source).href);
const directory=hostEndpointsV1("inspection",process.env).directory;
for(const entry of await readdir(directory)){
 if(!/^host-[0-9a-f]{12}\.json$/u.test(entry))continue;
 const path=join(directory,entry);
 const row=await readFile(path,"utf8").then(JSON.parse,()=>undefined);
 if(row?.identity?.root!==process.cwd())continue;
 const env={...process.env,SEMIO_MACHINE_STATE_DIRECTORY:row.identity.state||undefined};
 const status=await requestHostStatusV1({implementation:row.implementation,environment:env,timeoutMilliseconds:1000}).catch((error:Error)=>({error:error.name}));
 console.log(JSON.stringify({descriptor:{tag:entry,pid:row.pid,startedAt:row.startedAt,busy:row.busy,stopping:row.stopping,state:row.identity.state},status:status&&{pid:status.pid,inFlight:status.inFlight,queue:status.queue,reload:status.reload,slice:status.slice,owner:status.owner,plans:status.plans&&{total:status.plans.total,computed:status.plans.computed},error:status.error}}));
}
