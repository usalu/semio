import{expect,test}from"bun:test";
import{spawn}from"node:child_process";
import{existsSync,mkdtempSync,readFileSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{fileURLToPath}from"node:url";
import vectors from"./finished-child.json"with{type:"json"};

const launch=fileURLToPath(new URL("../🚀️launch/🟦️.ts",import.meta.url));

const wrapper=`const{runSealedDoorV1}=await import(${JSON.stringify(launch)});
const[child,...rest]=process.argv.slice(2);
process.exitCode=await runSealedDoorV1({launch:[child,...rest],snapshotPath:child,root:process.cwd(),environment:process.env,readsGraph:false,startReportMilliseconds:1000,onNotStarted:()=>{}});
`;

const child=`import{spawn}from"node:child_process";import{appendFileSync,writeSync}from"node:fs";
const[wrapper,note,holds,ending,megabytes,seconds]=process.argv.slice(2);
if(ending==="cancelled")process.on("SIGTERM",()=>process.exit(130));
writeSync(4,"ready\\n");
const leave=(command,args)=>{const left=spawn(command,args,{detached:true,stdio:["ignore","ignore","inherit"]});left.unref();appendFileSync(note,left.pid+"\\n");};
if(holds==="silent")leave("/bin/sleep",[seconds]);
if(holds==="chatty")leave("/bin/sh",["-c","while :; do echo left >&2; sleep 0.1; done"]);
if(holds==="nested"){const inner=spawn(process.execPath,[wrapper,import.meta.path,wrapper,note,"silent",ending,"0",seconds],{stdio:["ignore","inherit","inherit"]});inner.once("exit",code=>process.exit(code));}
else{
 const block=Buffer.alloc(1048576,"x");
 for(let written=0;written<Number(megabytes);written++)for(let offset=0;offset<block.length;){try{offset+=writeSync(2,block,offset);}catch(error){if(error.code!=="EAGAIN")throw error;Bun.sleepSync(1);}}
 writeSync(2,"last words\\n");
 if(ending==="paused"){spawn("/bin/sh",["-c","sleep 1; kill -CONT "+process.pid],{detached:true,stdio:"ignore"}).unref();process.kill(process.pid,"SIGSTOP");process.exit(0);}
 else if(ending==="cancelled"){writeSync(1,"waiting\\n");setInterval(()=>{},1000);}
 else if(ending.startsWith("SIG")){process.kill(process.pid,ending);setInterval(()=>{},1000);}
 else process.exit(Number(ending));
}
`;

for(const row of vectors.cases)test.skipIf(process.platform==="win32")(`🏁️ the wrapper returns within its bound with every byte after a child that ${row.name}`,async()=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-finished-child-")),outer=join(directory,"wrapper.mjs"),script=join(directory,"child.mjs"),note=join(directory,"left.pid");
 writeFileSync(outer,wrapper);writeFileSync(script,child);
 let timer:ReturnType<typeof setTimeout>|undefined;
 const language=("language" in row?row.language:"en") as "en"|"de";
 const run=spawn(process.execPath,[outer,script,outer,note,row.holds,row.ending,String(row.megabytes),String(vectors.holdSeconds)],{stdio:["ignore","pipe","pipe"],env:{...process.env,SEMIO_LANGUAGE:language}});
 try{
  let bytes=0,text="";
  run.stderr.on("data",(chunk:Buffer)=>{bytes+=chunk.length;text=(text+chunk.toString("utf8")).slice(-4096);});
  run.stdout.on("data",(chunk:Buffer)=>{if(chunk.toString("utf8").includes("waiting"))run.kill("SIGTERM");});
  const ended=new Promise<number|null>(settle=>run.once("exit",code=>settle(code)));
  const late=new Promise<"late">(settle=>{timer=setTimeout(()=>settle("late"),vectors.boundMilliseconds);});
  expect(await Promise.race([ended,late])).toBe(row.status);
  await new Promise<void>(settle=>{if(run.stderr.readableEnded)settle();else{run.stderr.once("end",()=>settle());setTimeout(settle,500);}});
  expect(bytes).toBeGreaterThanOrEqual(row.megabytes*1048576);
  if(row.holds!=="nested")expect(text).toContain("last words");
  if(row.holds==="nothing")expect(text).not.toContain(vectors.lines[language]);
  else expect(text).toContain(vectors.lines[language]);
 }finally{
  clearTimeout(timer);run.kill("SIGKILL");
  if(existsSync(note))for(const pid of readFileSync(note,"utf8").split("\n").filter(Boolean))try{process.kill(-Number(pid),"SIGKILL");}catch{}
  rmSync(directory,{recursive:true,force:true});
 }
},vectors.boundMilliseconds+5000);
