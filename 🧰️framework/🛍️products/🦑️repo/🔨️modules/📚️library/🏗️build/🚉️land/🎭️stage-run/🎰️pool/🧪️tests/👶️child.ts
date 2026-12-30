import {writeFileSync} from "node:fs";
import {join} from "node:path";
import {withStageOverlayV1} from "../../🟦️.ts";
import {runStageCliV1} from "../../⌨️command/🟦️.ts";
import {ports,request,still} from "./🎬️scene.ts";

const [mode,directory,live,stage]=process.argv.slice(2) as [string,string,string,string];
if(mode==="cli")process.exit(await runStageCliV1(live,["typecheck",stage],{},()=>{},{run:ports(directory) as never,notice:()=>{}}));
await withStageOverlayV1(request(live,stage),ports(directory,1,mode==="kill-body"?{journal:still as never}:{}),async overlay=>{
 if(mode==="kill-body"){writeFileSync(join(overlay,"✏️s/keep.txt"),"by a killed test\n");writeFileSync(join(overlay,"✏️s/killed.txt"),"k\n");process.kill(process.pid,"SIGKILL");await new Promise(()=>{});}
});
