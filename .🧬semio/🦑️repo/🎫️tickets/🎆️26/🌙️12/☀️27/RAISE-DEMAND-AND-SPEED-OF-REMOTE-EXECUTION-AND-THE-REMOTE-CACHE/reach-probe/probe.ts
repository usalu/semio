import {existsSync,readFileSync,readdirSync,statSync} from "node:fs";
import {spawnSync} from "node:child_process";
const t=process.argv[2]!,op=process.argv[3]!;
const run:Record<string,()=>unknown>={
 open:()=>readFileSync(t+"/out/b","utf8"),
 stat:()=>statSync(t+"/out/b").size,
 missing:()=>existsSync(t+"/out/nothing"),
 deep:()=>existsSync(t+"/out/deep/er/nothing"),
 list:()=>readdirSync(t+"/out"),
 child:()=>spawnSync("/bin/cat",[t+"/out/b"]).status,
 root:()=>readdirSync(t),
 inside:()=>readFileSync(t+"/in/a","utf8"),
};
try{console.log(op,"ok",JSON.stringify(run[op]!()));}catch(e){console.log(op,"error",(e as {code?:string}).code);}
