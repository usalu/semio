import {landImageInstallV1} from "../../🟦️.ts";

const [root,entry]=process.argv.slice(2) as [string,string];
const handle=await landImageInstallV1({root,entries:[entry]});
const row=await import(entry).then(module=>({value:module.value as number,where:module.where as string}),error=>({error:String(error).split("\n")[0]}));
process.stdout.write(JSON.stringify(row)+"\n");
handle.dispose();
