import {mkdirSync} from "node:fs";
import {join} from "node:path";
import {createCapacitySettleV1} from "../../⌨️command/🏁️settle/🟦️.ts";
import {buildDoorProcessPortsV1,runBuildDoorV1} from "../../../🚪️door/🟦️.ts";

const directory=process.argv[2]!,ports=buildDoorProcessPortsV1(),milliseconds=process.env.SEMIO_TEST_SETTLE_MILLISECONDS;
mkdirSync(join(directory,"workspace"),{recursive:true});process.chdir(join(directory,"workspace"));
const environment={...process.env,SEMIO_HOST_CAPACITY_DIRECTORY:join(directory,"gate"),SEMIO_SCHEDULER_DIRECTORY:join(directory,"scheduler"),SEMIO_LANGUAGE:"en"};
await runBuildDoorV1(process.cwd(),["capacity","run","--memory=100","--",...process.argv.slice(3)],environment,{...ports,exit:code=>{ports.exit(code);if(process.env.SEMIO_TEST_LEAK==="1")setInterval(()=>undefined,1000);},...milliseconds===undefined?{}:{settle:()=>createCapacitySettleV1({milliseconds:Number(milliseconds)})}});
