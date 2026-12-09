import {fleetFetchContextV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟦️.ts";
import {adoptGreenRepoReleaseV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/🟢️green/🟦️.ts";
const root="/Users/ueli/Documents/semio",out=process.argv[2]!;
const r=await adoptGreenRepoReleaseV1({binary:out+"/repo",context:fleetFetchContextV1(process.env,root),home:out+"/home"});
console.log(JSON.stringify({state:r.state,gen:r.receipt?.generation.slice(0,12)}));
