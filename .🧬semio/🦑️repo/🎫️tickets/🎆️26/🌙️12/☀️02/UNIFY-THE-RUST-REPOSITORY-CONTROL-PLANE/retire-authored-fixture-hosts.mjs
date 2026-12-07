/** 🧹️ Retires only the Graph host that still owns the private fixture checkout. */
import{readFile,readdir,realpath}from"node:fs/promises";
import{basename,join}from"node:path";
import{pathToFileURL}from"node:url";

const [source,workspace]=process.argv.slice(2),root=await realpath(workspace);
const from=path=>import(pathToFileURL(join(source,path)).href);
const {hostEndpointsV1}=await from("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/📨️protocol/📍️endpoint/🏠️host/🟨️.mjs");
const {processIdentityForPidV1}=await from("🧰️framework/🔨️modules/🏃️process/🔖️identity/🟨️.mjs");
const environment={...process.env,XDG_RUNTIME_DIR:join(root,".cache","rt")};
const endpoints=implementation=>hostEndpointsV1(implementation,environment,process.platform,undefined,root);
const {directory}=endpoints("0".repeat(64));
const names=await readdir(directory).catch(error=>{if(error.code==="ENOENT")return [];throw error;});
const alive=({pid,startMs})=>{
 try{return processIdentityForPidV1(pid).startMs===startMs;}catch{return false;}
};
const stopped=[];
for(const name of names){
 if(!/^host-[0-9a-f]{12}\.json$/u.test(name))continue;
 const row=JSON.parse(await readFile(join(directory,name),"utf8"));
 if(row.identity?.root!==root||!Number.isSafeInteger(row.pid)||row.pid<=1||!Number.isSafeInteger(row.startMs)||row.startMs<=0)continue;
 const registered=endpoints(row.implementation);
 if(name!==basename(registered.descriptor)||row.endpoint!==registered.endpoint||row.identity.state!==registered.identity.state||!alive(row))continue;
 process.kill(row.pid,"SIGTERM");
 stopped.push(row);
}
async function waitForExit(rows,milliseconds){
 const deadline=performance.now()+milliseconds;
 while(rows.some(alive)&&performance.now()<deadline)await Bun.sleep(100);
 return rows.filter(alive);
}
const forced=[];
for(const row of await waitForExit(stopped,8000)){
 if(!alive(row))continue;
 try{process.kill(row.pid,"SIGKILL");forced.push(row);}catch(error){if(error.code!=="ESRCH")throw error;}
}
const remaining=await waitForExit(forced,4000);
if(remaining.length)throw Error("Private Graph fixture hosts still present after termination: "+remaining.map(row=>row.pid).join(", "));
console.log(JSON.stringify({retired:stopped.map(row=>row.pid),forced:forced.map(row=>row.pid)}));
