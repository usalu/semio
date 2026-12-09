import {runFleetCliV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/⌨️command/🟦️.ts";
const lines:string[]=[];
const code=await runFleetCliV1(process.cwd(),["status"],process.env,line=>lines.push(line));
if(process.env.FLEET_SHOW)console.log(lines.join("\n"));
console.error("lines",lines.length,"exit",code);
process.exit(code);
