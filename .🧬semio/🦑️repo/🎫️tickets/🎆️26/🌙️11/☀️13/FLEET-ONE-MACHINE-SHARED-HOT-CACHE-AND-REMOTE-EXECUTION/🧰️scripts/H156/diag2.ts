/** H156 diagnostic 2: the delegate test fixture run by the pool, with every byte it prints. */
import {test} from "bun:test";
import {mkdirSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {createWarmPoolV1,writeWarmPreloadV1} from "../../../🏊️delegate/🟨️.mjs";
import {tempRoot,waitFor} from "../../🟦️.ts";

test("diag2",async()=>{
 const root=tempRoot("delegate-");mkdirSync(join(root,"mods"));const count=60,lines:string[]=[];
 for(let i=0;i<count;i++)writeFileSync(join(root,"mods","m"+i+".mjs"),(i+1<count?`import "./m${i+1}.mjs";\n`:"")+`export const v${i}=${JSON.stringify(Array.from({length:200},(_,k)=>"x"+k+"y"+i))}.join("");\n`);
 writeFileSync(join(root,"main.mjs"),`import "./mods/m0.mjs";
if(process.argv.includes("--hang")){process.on("SIGINT",()=>process.exit(130));setInterval(()=>{},1000);}
else{console.log(JSON.stringify({argv:process.argv.slice(2),cwd:process.cwd(),env:process.env.TEST_VAR??null,removed:process.env.TEST_GONE??null}));console.error("to stderr");if(process.argv.includes("--fail"))process.exit(3);}
`);
 const preload=writeWarmPreloadV1(root),log=(kind:string,detail:string)=>lines.push("log "+kind+" "+detail);
 const pool=createWarmPoolV1({command:["bun","--preload",preload,join(root,"main.mjs")],environment:{...process.env,SEMIO_WARM_MODULES:JSON.stringify([join(root,"mods","m0.mjs")]),TEST_GONE:"x"},cwd:root,size:1,idleMilliseconds:60000,log});pool.top();
 lines.push("idle "+await waitFor(()=>pool.idleCount()===1,15000)+" "+JSON.stringify(pool.memory()));
 const worker=pool.take()!,out:string[]=[];
 const result=await pool.run(worker,{argv:["run","p:build","--fail"],cwd:tempRoot("delegate-cwd-"),env:{TEST_VAR:"v",TEST_GONE:null}},{onOutput:(s:string,t:string)=>{out.push(s+":"+t);}});
 lines.push("run "+JSON.stringify(result)+" "+JSON.stringify(out)+" preload="+preload+" root="+root);
 await pool.close();
 throw new Error("H156-DIAG2\n"+lines.join("\n"));
},60000);
