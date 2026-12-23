import {test} from "bun:test";
import {execFileSync} from "node:child_process";
import {homedir} from "node:os";

/** 🔬️ Read-only census of the home cache of the machine that runs it: sizes by folder and the pins of its content store. */
test("disk census",()=>{
 const home=process.env.SEMIO_CENSUS_HOME??homedir(),run=(command:string)=>{try{return execFileSync("sh",["-c",command],{encoding:"utf8",maxBuffer:8<<20,timeout:600000,cwd:home});}catch(error){return String((error as{stdout?:string}).stdout??error);}};
 console.log("HOME",home);
 console.log(run("du -skx .cache/* .cache/semio/* .cache/semio/cas/* 2>/dev/null | sort -rn | head -30"));
 console.log(run("ls -l .cache/semio/cas .cache/semio/cas/pins 2>/dev/null | head -60; df -k ."));
},900000);
