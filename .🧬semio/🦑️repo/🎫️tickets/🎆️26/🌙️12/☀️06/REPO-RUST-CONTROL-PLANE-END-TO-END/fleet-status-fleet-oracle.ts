import {readRemoteExecutionFleetFactsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚢️status/🟦️.ts";
const faults:unknown[]=[];
try{const fleet=await readRemoteExecutionFleetFactsV1({root:process.cwd(),environment:process.env,cacheFault:fault=>{faults.push(fault);}});console.log(JSON.stringify({fleet:fleet??null,fault:faults[0]??null},null,1));}
catch(error){console.log(JSON.stringify({error:String((error as Error).message??error)}));}
