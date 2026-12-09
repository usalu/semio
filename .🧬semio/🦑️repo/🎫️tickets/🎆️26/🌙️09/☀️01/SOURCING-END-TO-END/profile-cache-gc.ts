import {homedir} from "node:os";
import {join} from "node:path";
import {cacheRunnerPortsV1,measureCacheTreeV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🏃️runner/🟦️.ts";
import {adoptCasV1,casPlacesOfWorkspaceV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🧲️adopt/🟦️.ts";
import {collectCasV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🧹️collector/🟦️.ts";
import {casHomeOfV1,casJudgementV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/⌨️command/🟦️.ts";
import {casAreasOfWorkspaceV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/📂️areas/🟦️.ts";
import {measureCasPartitionV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🌡️partition/🟦️.ts";
import {collectMachineBoundsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts";
import {casRootV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🗃️store/🟦️.ts";

const root=process.cwd(),which=process.argv[2]??"measure",started=Date.now(),signal=new AbortController().signal;
let lines=0;const ports=cacheRunnerPortsV1({signal,progress:async stage=>{if(lines++<3||lines%20===0)console.error("[progress]",stage);},exclusive:async()=>({release(){}})});
if(which==="measure"){
 const result=await measureCacheTreeV1(join(homedir(),".l","3f08"),ports,5000000,"source-snapshots/3f08");
 console.log(JSON.stringify({what:which,ms:Date.now()-started,entries:result.entries,bytes:result.bytes,partial:result.partial}));
}else if(which==="bounds"){
 const result=await collectMachineBoundsV1({workspace:root,home:homedir(),tmp:process.env.TMPDIR??"/tmp",uid:process.getuid?.()??0,environment:process.env,dryRun:true},"en",signal);
 console.log(JSON.stringify({what:which,ms:Date.now()-started,lines:result.lines,freed:result.freed}).slice(0,1500));
}else if(which==="collect"){
 const home=homedir(),store=casRootV1(process.env,process.platform,home),partition=measureCasPartitionV1(store);
 let t=Date.now();const lap=(name:string)=>{console.error("[lap]",name,Date.now()-t);t=Date.now();};
 const {policy}=await casJudgementV1(store,partition);lap("judgement");
 const areas=await casAreasOfWorkspaceV1(root,home);lap("areas");
 const result=await collectCasV1({root:store,policy,areas,externalBytes:0,partition,signal,dryRun:true});lap("collect");
 console.log(JSON.stringify({what:which,ms:Date.now()-started,result}).slice(0,600));
}else{
 const home=homedir(),store=casRootV1(process.env,process.platform,home);
 const result=await adoptCasV1({root:store,places:casPlacesOfWorkspaceV1(root),signal,dryRun:true,progress:event=>console.error("[adopt]",JSON.stringify(event))});
 console.log(JSON.stringify({what:which,ms:Date.now()-started,...result}));
}
