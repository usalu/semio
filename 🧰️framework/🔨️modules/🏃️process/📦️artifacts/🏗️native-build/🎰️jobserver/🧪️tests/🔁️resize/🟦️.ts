import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {homedir,tmpdir} from "node:os";
import {join} from "node:path";
import fixture from "./🔣️.json" with {type:"json"};
import {createJobserverV1,defaultJobserverStyleV1,jobserverMakeflagsV1,type JobSlotV1} from "../../🟦️.ts";

type Step=Readonly<{op:"acquire";count:number;granted:number}|{op:"release";all?:boolean;count?:number}|{op:"resize";tokens:number}>;

test("the resize fixture holds for every scenario on the real pool",async()=>{
 for(const scenario of fixture.scenarios){
  const directory=mkdtempSync(join(tmpdir(),"jobserver-resize-")),server=await createJobserverV1({version:1,tokens:scenario.tokens,style:defaultJobserverStyleV1()},directory);
  try{
   const held:JobSlotV1[]=[];
   for(const step of scenario.steps as readonly Step[]){
    if(step.op==="acquire"){let granted=0;for(let index=0;index<step.count;index++){const slot=server.tryAcquire();if(slot===null)break;held.push(slot);granted++;}expect({scenario:scenario.name,step,granted}).toEqual({scenario:scenario.name,step,granted:step.granted});}
    else if(step.op==="release"){const count=step.all?held.length:step.count!;for(let index=0;index<count;index++)held.pop()!.release();}
    else{server.resize(step.tokens);expect(server.config.tokens).toBe(step.tokens);}
   }
   for(const slot of held.splice(0))slot.release();
  }finally{server.close();rmSync(directory,{recursive:true,force:true});}
 }
});

test("a waiting acquire is served when the pool grows",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"jobserver-resize-")),server=await createJobserverV1({version:1,tokens:1,style:defaultJobserverStyleV1()},directory);
 try{
  const first=await server.acquire(),second=server.acquire();
  let served=false;void second.then(()=>{served=true;});
  await new Promise(resolve=>setTimeout(resolve,30));expect(served).toBe(false);
  server.resize(2);
  const slot=await second;expect(served).toBe(true);slot.release();first.release();
 }finally{server.close();rmSync(directory,{recursive:true,force:true});}
});

test("a size outside the pool is refused",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"jobserver-resize-")),server=await createJobserverV1({version:1,tokens:2,style:defaultJobserverStyleV1()},directory);
 try{for(const size of [0,-1,1.5,1025,Number.NaN])expect(()=>server.resize(size)).toThrow();}finally{server.close();rmSync(directory,{recursive:true,force:true});}
});

const channel=(()=>{for(const root of [process.env.SEMIO_TEST_CHECKOUT,process.cwd(),"/Users/ueli/Documents/semio"]){if(root===undefined)continue;try{const value=/^channel\s*=\s*"([^"]+)"/mu.exec(readFileSync(join(root,"rust-toolchain.toml"),"utf8"))?.[1];if(value!==undefined)return value;}catch{}}return undefined;})();
const toolchainBin=(()=>{try{const base=join(process.env.RUSTUP_HOME??join(homedir(),".rustup"),"toolchains"),name=readdirSync(base).find(entry=>channel!==undefined&&entry.startsWith(channel+"-"));const bin=name===undefined?undefined:join(base,name,"bin");return bin!==undefined&&existsSync(join(bin,process.platform==="win32"?"cargo.exe":"cargo"))?bin:undefined;}catch{return undefined;}})();

(toolchainBin!==undefined&&process.platform!=="win32"?test:test.skip)("the real Cargo follows a pool that grows while it builds",async()=>{
 const root=realpathSync(mkdtempSync(join(realpathSync(tmpdir()),"jobserver-cargo-"))),log=join(root,"log.txt"),count=8;
 try{
  writeFileSync(join(root,"Cargo.toml"),`[workspace]\nresolver="2"\nmembers=[${Array.from({length:count},(_,index)=>`"c${index}"`).join(",")}]\n`);
  for(let index=0;index<count;index++){
   mkdirSync(join(root,`c${index}`,"src"),{recursive:true});
   writeFileSync(join(root,`c${index}`,"Cargo.toml"),`[package]\nname="c${index}"\nversion="0.1.0"\nedition="2021"\nbuild="build.rs"\n`);
   writeFileSync(join(root,`c${index}`,"src","lib.rs"),"");
   writeFileSync(join(root,`c${index}`,"build.rs"),`use std::io::Write;fn main(){let log=std::env::var("JOBS_LOG").unwrap();let mut file=std::fs::OpenOptions::new().append(true).open(&log).unwrap();let now=||std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis();file.write_all(format!("s ${index} {}\\n",now()).as_bytes()).unwrap();std::thread::sleep(std::time::Duration::from_millis(1200));file.write_all(format!("e ${index} {}\\n",now()).as_bytes()).unwrap();}\n`);
  }
  writeFileSync(log,"");
  const directory=join(root,"pool"),server=await createJobserverV1({version:1,tokens:1,style:defaultJobserverStyleV1()},directory),flags=jobserverMakeflagsV1(1,server.endpoint,defaultJobserverStyleV1());
  const environment:Record<string,string>={PATH:toolchainBin+":/usr/bin:/bin",HOME:process.env.HOME??homedir(),RUSTUP_HOME:process.env.RUSTUP_HOME??join(homedir(),".rustup"),CARGO_HOME:join(root,"home"),CARGO_TARGET_DIR:join(root,"target"),JOBS_LOG:log,CARGO_MAKEFLAGS:flags,MAKEFLAGS:flags};
  const child=Bun.spawn([join(toolchainBin!,"cargo"),"build","--offline","--config",`build.rustc="${join(toolchainBin!,"rustc")}"`,"--config",'build.rustc-wrapper=""',"--manifest-path",join(root,"Cargo.toml")],{env:environment,cwd:root,stdout:"pipe",stderr:"pipe"});
  while(readFileSync(log,"utf8").length===0)await new Promise(resolve=>setTimeout(resolve,20));await new Promise(resolve=>setTimeout(resolve,400));const resizedAt=Date.now();server.resize(4);
  const code=await child.exited;expect(code,await new Response(child.stderr).text()).toBe(0);
  server.close();
  const rows=readFileSync(log,"utf8").trim().split("\n").map(line=>line.split(" ")).map(([kind,id,at])=>({kind,id:id!,at:Number(at)}));
  const events=rows.map(row=>({at:row.at,delta:row.kind==="s"?1:-1})).sort((a,b)=>a.at-b.at||a.delta-b.delta);
  let running=0,before=0,after=0;
  for(const event of events){running+=event.delta;if(event.at<resizedAt)before=Math.max(before,running);else after=Math.max(after,running);}
  expect(before,JSON.stringify({rows,resizedAt})).toBe(1);expect(after).toBeGreaterThanOrEqual(3);expect(after).toBeLessThanOrEqual(4);
 }finally{rmSync(root,{recursive:true,force:true});}
},120000);
