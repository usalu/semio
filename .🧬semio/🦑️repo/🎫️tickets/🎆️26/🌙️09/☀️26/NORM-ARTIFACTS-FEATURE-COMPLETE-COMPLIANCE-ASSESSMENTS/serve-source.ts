import { join } from "node:path";
import { pathToFileURL } from "node:url";

const root=process.cwd(),args=process.argv.slice(2);
if(args.includes("--help")){
 console.log("repo tools exec --light bun -- <ticket>/serve-source.ts start <project:target> --name=<distinct-id> --source=<live|snapshot> [--exclude-dependencies] [--wait-ready] [-- <arguments>]");
}else{
 const source=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🛰️serve/⌨️command/🟦️.ts");
 const {runServeCommandV1}=await import(pathToFileURL(source).href);
 try{process.exitCode=await runServeCommandV1(root,args,{environment:process.env,write:console.log,progress:console.error});}
 catch(error){console.error((error as Error).message);process.exitCode=2;}
}
