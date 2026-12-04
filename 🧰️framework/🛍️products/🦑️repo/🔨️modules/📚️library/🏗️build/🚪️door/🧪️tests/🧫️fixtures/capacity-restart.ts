import {appendFileSync,existsSync} from "node:fs";
import {runBuildDoorV1} from "../../🟦️.ts";

const marker=process.argv[2]!;
const ports={write:()=>{},error:()=>{},exit:(code:number)=>{process.exitCode=code;},load:async()=>({runCapacityCommandV1:async(_args:unknown,context:{onChildStart?:()=>void})=>{
 if(process.argv[3]==="postspawn"){context.onChildStart?.();appendFileSync(marker,"child-started\n");throw Object.assign(Error("publication changed after child"),{code:"SEMIO_STALE_IMPLEMENTATION",moved:[]});}
 const first=!existsSync(marker);appendFileSync(marker,first?"before-child\n":"child-started\n");
 if(first)throw Object.assign(Error("Stale loaded exact Source reader; restart required"),{code:"SEMIO_STALE_IMPLEMENTATION",moved:[]});
 return 0;
}})};
await runBuildDoorV1(process.cwd(),["repo","capacity","run","--memory=1","--","probe"],process.env,ports);
