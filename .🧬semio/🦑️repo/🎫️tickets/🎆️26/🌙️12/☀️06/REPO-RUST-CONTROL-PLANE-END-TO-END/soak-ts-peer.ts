import {mkdirSync} from "node:fs";
import {joinV1,runV1,seedV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
const [mode,worktree,storeRoot,originId]=process.argv.slice(2) as [string,string,string,string];
const options={worktree,storeRoot,originId,groupId:"soak",pollMilliseconds:100,scanSeconds:3,debounceMilliseconds:50,logFiles:[] as string[],minimumUptimeMilliseconds:0,restartJitterMilliseconds:0};
mkdirSync(worktree,{recursive:true});
if(mode==="seed")await seedV1(options);
else if(mode==="join")await joinV1(options);
else{const abort=new AbortController();process.on("SIGTERM",()=>abort.abort());await runV1(options,abort.signal,event=>console.log(JSON.stringify(event)));}
