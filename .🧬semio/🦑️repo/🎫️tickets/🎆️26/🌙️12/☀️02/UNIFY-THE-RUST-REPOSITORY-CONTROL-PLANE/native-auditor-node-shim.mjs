import {spawnSync} from "node:child_process";
const executable=process.env.SEMIO_ISOLATED_BUN;
if(!executable)throw Error("Pinned Bun required");
globalThis.Bun={TOML:{parse(text){
 const result=spawnSync(executable,["-e","const text=await new Response(Bun.stdin.stream()).text();console.log(JSON.stringify(Bun.TOML.parse(text)))"],{cwd:"/private/tmp",input:text,encoding:"utf8",timeout:5000,maxBuffer:16*1024*1024});
 if(result.status!==0)throw Error("TOML parser unavailable: "+result.stderr);
 return JSON.parse(result.stdout);
}}};
