/** 👶️ A test file that never ends, for the stop proof: it starts a child and a reparented daemon that both ignore SIGTERM and SIGINT and write their pids to the proof's folder. A cancel ends the child; the daemon, which left the run's tree, and a stand-in for a shared service started through the resident's real starter must both keep running. Without that folder it does nothing. */
import {test} from "bun:test";
import {spawn} from "node:child_process";
import {join} from "node:path";
import {spawnDetachedV1} from "../../../../🏡️resident/🏗️composition/🌐️host/🪂️detach/🟨️.mjs";

const stubborn=(file:string):string=>`process.on("SIGTERM",()=>{});process.on("SIGINT",()=>{});require("node:fs").writeFileSync(${JSON.stringify(file)},String(process.pid));setInterval(()=>{},1000);setTimeout(()=>process.exit(),60000);`;

test("holds its processes until it is stopped",async()=>{
 const directory=process.env.SEMIO_STOP_PROOF_DIRECTORY;
 if(!directory)return;
 spawn(process.execPath,["-e",stubborn(join(directory,"child.pid"))],{stdio:"ignore"});
 const daemon=`require("node:child_process").spawn(process.execPath,["-e",${JSON.stringify(stubborn(join(directory,"daemon.pid")))}],{detached:true,stdio:"ignore"}).unref();`;
 spawn(process.execPath,["-e",daemon],{stdio:"ignore"});
 spawnDetachedV1({argv:[process.execPath,"-e",stubborn(join(directory,"service.pid"))],cwd:directory,env:process.env,log:join(directory,"service.log")});
 await new Promise(()=>{setTimeout(()=>process.exit(),60000);});
},90000);
