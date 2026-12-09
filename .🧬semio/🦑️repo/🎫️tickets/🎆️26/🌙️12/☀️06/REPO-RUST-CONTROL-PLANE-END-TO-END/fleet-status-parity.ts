import {runFleetCliV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/⌨️command/🟦️.ts";
const out:string[]=[];
const code=await runFleetCliV1(process.cwd(),process.argv.slice(2),process.env,line=>out.push(line));
process.stdout.write(out.join("\n")+"\n");
process.exit(code);
