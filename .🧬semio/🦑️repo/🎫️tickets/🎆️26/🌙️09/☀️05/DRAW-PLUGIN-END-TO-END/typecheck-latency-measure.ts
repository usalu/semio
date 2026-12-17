import {runTypecheckCliV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/⌨️command/🟦️.ts";

const root=process.cwd(),file=process.argv[2]!,begin=performance.now(),stamp=():string=>"+"+((performance.now()-begin)/1000).toFixed(1)+"s";
const code=await runTypecheckCliV1(root,["--local","--",file],{...process.env,SEMIO_LANGUAGE:"en"},line=>console.log(stamp(),"result",line),{notice:line=>console.error(stamp(),line.slice(0,240))});
console.error(stamp(),"exit",code);
