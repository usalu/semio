/** H156 diagnostic: what a warm worker prints when it fails. */
import {test} from "bun:test";
import {mkdirSync,mkdtempSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createWarmPoolV1,writeWarmPreloadV1} from "../../../🏊️delegate/🟨️.mjs";
import {waitFor} from "../../🟦️.ts";

test("diag",async()=>{
 const root=mkdtempSync(join(tmpdir(),"diag-")),door=join(root,"door");mkdirSync(door);
 writeFileSync(join(root,"mod.mjs"),"export const x=1;\n");
 writeFileSync(join(door,"main.mjs"),`import "../mod.mjs";\nprocess.stderr.write("to stderr\\n");process.stdout.write("to stdout "+JSON.stringify(process.argv.slice(2))+"\\n");\n`);
 const lines:string[]=[];
 lines.push("bun "+process.versions.bun+" "+process.execPath+" "+process.platform+" "+process.arch);
 const preload=writeWarmPreloadV1(root),log=(kind:string,detail:string)=>lines.push("log "+kind+" "+detail);
 const pool=createWarmPoolV1({command:[process.execPath,"--preload",preload,join(door,"main.mjs")],environment:{...process.env,SEMIO_WARM_MODULES:JSON.stringify([join(root,"mod.mjs")])},cwd:root,size:1,idleMilliseconds:60000,log});
 pool.top();
 lines.push("idle "+await waitFor(()=>pool.idleCount()===1,20000)+" "+JSON.stringify(pool.memory()));
 const worker=pool.take();
 if(worker){const out:string[]=[];const result=await pool.run(worker,{argv:["repo","progress"],cwd:root},{onOutput:(s:string,t:string)=>{out.push(s+":"+t);}});lines.push("run "+JSON.stringify(result)+" "+JSON.stringify(out));}
 const{spawnSync}=await import("node:child_process");
 const direct=spawnSync(process.execPath,[join(door,"main.mjs"),"repo","x"],{encoding:"utf8"});
 lines.push("direct "+direct.status+" "+JSON.stringify(direct.stdout)+" "+JSON.stringify(direct.stderr));
 const bare=spawnSync("bun",[join(door,"main.mjs"),"repo","y"],{encoding:"utf8"});
 lines.push("bare "+bare.status+" "+bare.error+" "+JSON.stringify(bare.stdout)+" "+JSON.stringify(bare.stderr)+" PATH="+process.env.PATH);
 {
  const dir=mkdtempSync(join(tmpdir(),"dd-"));mkdirSync(join(dir,"mods"));const count=60;
  for(let i=0;i<count;i++)writeFileSync(join(dir,"mods","m"+i+".mjs"),(i+1<count?`import "./m${i+1}.mjs";\n`:"")+`export const v${i}=${JSON.stringify(Array.from({length:200},(_,k)=>"x"+k+"y"+i))}.join("");\n`);
  writeFileSync(join(dir,"main.mjs"),`import "./mods/m0.mjs";
if(process.argv.includes("--hang")){process.on("SIGINT",()=>process.exit(130));setInterval(()=>{},1000);}
else{console.log(JSON.stringify({argv:process.argv.slice(2),cwd:process.cwd(),env:process.env.TEST_VAR??null,removed:process.env.TEST_GONE??null}));console.error("to stderr");if(process.argv.includes("--fail"))process.exit(3);}
`);
  const r=spawnSync("bun",[join(dir,"main.mjs"),"run","p:build"],{cwd:dir,encoding:"utf8",env:{...process.env,TEST_GONE:"x",TEST_VAR:"c"}});
  lines.push("delegate-fixture "+r.status+" "+r.error+" "+JSON.stringify(r.stdout)+" "+JSON.stringify(r.stderr).slice(0,600)+" "+dir);
 }
 await pool.close();
 throw new Error("H156-DIAG\n"+lines.join("\n"));
},60000);
