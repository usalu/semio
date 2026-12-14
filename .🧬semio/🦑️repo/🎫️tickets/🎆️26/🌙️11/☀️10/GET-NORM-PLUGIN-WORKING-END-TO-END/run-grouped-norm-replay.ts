#!/usr/bin/env repo
import {resolve,join} from "node:path";
import {startToolV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🧰️tools/🟦️.ts";
import {terminateOwnedChildTreeGracefullyV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🪓️termination/🟦️.ts";
import {repoPlaywrightBrowsersPath} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
import {selectNormReplayCohortV1} from "./norm-replay-cohort.ts";
import {loadGroupedNormReplayV1} from "./grouped-norm-loader.ts";

const root=resolve(import.meta.dirname,"../../../../../../.."),[source,cohort,portText,...routes]=process.argv.slice(2),port=Number(portText);
if(!source||!cohort||!Number.isInteger(port)||port<1||port>65535)throw Error("Expected source snapshot, cohort, port and route IDs");
const {core:{groupedNormReplayV1,probeGroupedReplayV1},verdict:{normFullBatchesV1}}=await loadGroupedNormReplayV1();
const fullGate=cohort==="full"&&routes.length===0;
selectNormReplayCohortV1(cohort,fullGate?normFullBatchesV1.flat():routes);
const grant=process.env.SEMIO_HOST_CAPACITY_GRANT,plan=JSON.parse(process.env.SEMIO_HOST_CAPACITY_PLAN??"null");
if(process.env.SEMIO_HOST_CAPACITY==="off"||!grant||plan?.id!==grant||!Number.isFinite(plan.memoryMegabytes)||plan.memoryMegabytes<1792)throw Error("An inherited 1792 MB capacity grant is required");
const controller=new AbortController(),timeout=AbortSignal.timeout(fullGate?64800000:21600000),signal=AbortSignal.any([controller.signal,timeout]);
let interrupted=0;
const interrupt=()=>{interrupted=130;controller.abort();},terminate=()=>{interrupted=143;controller.abort();};
process.once("SIGINT",interrupt);process.once("SIGTERM",terminate);
try{
 const result=await groupedNormReplayV1({root,source:resolve(source),cohort,routes,port,fullGate,server:join(import.meta.dirname,"serve-play-native.ts"),suite:join(root,"✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️.ts"),browserPath:repoPlaywrightBrowsersPath(root),environment:process.env,signal},{
  start:(args,env)=>startToolV1("repo",args,{cwd:root,env,stdio:["pipe","pipe","pipe"]}),
  stop:child=>terminateOwnedChildTreeGracefullyV1(child,{graceMilliseconds:10000}),
  probe:probeGroupedReplayV1,
  write:text=>process.stdout.write(text),
 });
 process.exitCode=result;
}catch(error){if(interrupted)process.exitCode=interrupted;else{console.error(error);process.exitCode=1;}}
finally{process.removeListener("SIGINT",interrupt);process.removeListener("SIGTERM",terminate);}