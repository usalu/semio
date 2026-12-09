import{runIsolatedFleetCollectChildV1,type IsolatedCollectSpecV1}from"../🟦️.ts";
import{cacheHostFleetCollectorsV1,realFleetCollectorsV1}from"../../🔌️real/🟦️.ts";

/** 🧒️ The program of one isolated collection (`bun <this file> '<spec json>'`): the collectors of this machine from the code on disk now. */
if(import.meta.main){
 const spec=JSON.parse(process.argv[2]??"{}") as IsolatedCollectSpecV1,controller=new AbortController();
 process.on("SIGTERM",()=>controller.abort());
 const collectors=spec.cacheHostCasRoot===undefined?realFleetCollectorsV1({root:spec.root,environment:process.env}):cacheHostFleetCollectorsV1(spec.cacheHostCasRoot,spec.home);
 process.exit(await runIsolatedFleetCollectChildV1(spec,collectors,line=>{process.stdout.write(JSON.stringify(line)+"\n");},controller.signal));
}
