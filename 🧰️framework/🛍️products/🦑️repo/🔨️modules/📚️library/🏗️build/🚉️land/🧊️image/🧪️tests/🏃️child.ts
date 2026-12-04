import {existsSync} from "node:fs";
import imagePolicy from "../🔣️.json" with {type:"json"};
import {landImageInstallV1,runLandImagedV1} from "../🟦️.ts";

const [mode,root,entry,go]=process.argv.slice(2) as [string,string,string,string];
const wait=async(file:string):Promise<void>=>{while(!existsSync(file))await new Promise(accept=>setTimeout(accept,20));};
const finish=(row:unknown):void=>{process.stdout.write(JSON.stringify(row)+"\n");};

if(mode==="install"||mode==="install-now"){
 const handle=await landImageInstallV1({root,entries:[entry],policy:mode==="install"?imagePolicy:{...imagePolicy,capture:{...imagePolicy.capture,brokenWaitMilliseconds:0}}});
 finish({started:true,digest:handle.image.digest,files:handle.image.files.map(row=>row.path)});
 await wait(go);
 const late=await import(entry.replace("command.ts","late.ts")).then(module=>({value:module.value as number}),error=>({error:String(error)}));
 const policy=await import(entry.replace("command.ts","policy.json")).then(module=>({value:module.default.v as number}),error=>({error:String(error)}));
 const gone=await import(entry.replace("command.ts","gone.ts")).then(module=>({value:module.gone as number}),error=>({error:String(error)}));
 finish({late,policy,gone,unseen:handle.unseen()});
 handle.dispose();
}else{
 const code=await runLandImagedV1(entry,root,[mode==="short"?"status":"check",go],process.env);
 process.exitCode=code;
}
