/** 🧪️ One dry pass of the stage refused-edits-are-told on the real store: switch, state, log, secured texts and laid stages lie in a scratch root, the stages of the hub are read where they are, the message port only writes down what it would send. Usage: bun refused-told-dry.ts <mirror of the stage> <scratch root> [mode] */
import {appendFileSync,mkdirSync,writeFileSync,existsSync} from "node:fs";
import {join} from "node:path";
import {homedir} from "node:os";
const [mirror,root,mode="tell"]=process.argv.slice(2),LIVE="/Users/ueli/Documents/semio",MODULE="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🧩️not-live/🟦️.ts";
const from=performance.now(),used=process.cpuUsage();
const m=await import(join(mirror!,MODULE));
const switchFile=join(root!,...m.NOT_LIVE_POLICY_V1.switchPath.split("/"));
if(!existsSync(switchFile)){mkdirSync(join(switchFile,".."),{recursive:true});writeFileSync(switchFile,JSON.stringify({mode}));}
const ports=m.realNotLivePortsV1(root,"g1-server","/Users/Shared/semio-store",{checkout:LIVE,kept:join(root!,"kept"),stages:join(root!,"stages")});
const hub=m.realNotLivePortsV1(root,"g1-server","/Users/Shared/semio-store",{stages:join(homedir(),".local","share","semio")}).replaced!;
const turn=await m.notLiveTurnV1({...ports,replaced:{...ports.replaced,stages:hub.stages,stageText:hub.stageText,stageMark:hub.stageMark},tail:()=>"",live:(path:string)=>m.liveDigestV1(LIVE,path),report:()=>{throw Error("no blocker in a dry pass");},send:async(to:string,key:string,en:string,de:string)=>{appendFileSync(join(root!,"notes.jsonl"),JSON.stringify({to,key,en,de})+"\n");return "sent";}});
const cpu=process.cpuUsage(used);
console.log(JSON.stringify({turn,wallMs:Math.round(performance.now()-from),cpuMs:Math.round((cpu.user+cpu.system)/1000),peakMB:Math.round(process.resourceUsage().maxRSS/1024/(process.resourceUsage().maxRSS>1e8?1024:1))}));
