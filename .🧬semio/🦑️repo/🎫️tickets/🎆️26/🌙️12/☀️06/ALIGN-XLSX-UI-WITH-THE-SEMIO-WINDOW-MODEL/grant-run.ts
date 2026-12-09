import {spawn} from "node:child_process";
import {withRootCommandCapacityV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts";
const [megabytes,...command]=process.argv.slice(2);
const code=await withRootCommandCapacityV1("measure semio_hub_stdio_semio compile peak",async environment=>await new Promise<number>(done=>{
 const child=spawn(command[0]!,command.slice(1),{stdio:"inherit",env:{...process.env,...environment}});
 child.on("exit",(status,signal)=>done(status??(signal?128:1)));
}),{megabytes:Number(megabytes)});
process.exit(code);
