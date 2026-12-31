/** 🦀️ Offers one `cargo check` of a package on live's text (class `cargo`; the one entry laid over is the manifest itself, unchanged) to one named machine and prints the answer; nothing is compiled on this machine. Usage, from the checkout root on the hub, through class-trial.py: bun offer-cargo.ts <machine> <MB> <Cargo.toml of the package> */
import {createHash} from "node:crypto";
import {readFileSync,realpathSync} from "node:fs";
const root=realpathSync(process.cwd()),build=root+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/",[machine,megabytes,manifest]=process.argv.slice(2) as [string,string,string];
const {offloadCheckoutTestV1}=await import(build+"🌐️remote-execution/🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts"),stop=new AbortController();
for(const name of ["SIGINT","SIGTERM"] as const)process.once(name,()=>stop.abort());
const bytes=readFileSync(root+"/"+manifest),sha=createHash("sha256").update(bytes).digest("hex"),value={entries:[{path:manifest,op:"write" as const,base:sha,after:sha}],gate:{kind:"cargo" as const,paths:[manifest]}},answer=await offloadCheckoutTestV1({root,memoRoot:root,environment:{...process.env},file:manifest,needMegabytes:Number(megabytes),target:{platform:"darwin-arm64",worker:machine},overlay:{value,bytes:new Map([[sha,bytes]])},budgetSeconds:840,language:"en",signal:stop.signal} as never) as {kind:string;result?:{exitCode?:number;tail?:string}};
console.log(JSON.stringify(answer,null,1).slice(0,6000));process.exit(answer.kind==="done"?answer.result?.exitCode??1:2);
