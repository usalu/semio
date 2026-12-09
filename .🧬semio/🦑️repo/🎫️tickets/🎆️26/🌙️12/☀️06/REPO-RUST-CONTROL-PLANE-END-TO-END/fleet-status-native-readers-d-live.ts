import {runFleetCliV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/⌨️command/🟦️.ts";
const lines:string[]=[];
const code=await runFleetCliV1(process.cwd(),["status",...process.argv.slice(2)],process.env,line=>lines.push(line));
console.log(lines.join("\n"));
console.error("exit",code);
