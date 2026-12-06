import {createServer} from "node:net";
import {mkdtempSync,mkdirSync,writeFileSync,readFileSync,rmSync,statSync} from "node:fs";
import {resolve,join,dirname} from "node:path";
import {fileURLToPath} from "node:url";

const ticket=resolve(fileURLToPath(new URL(".",import.meta.url))),repo=resolve(process.argv[2]!),historical=process.argv.includes("--historical");
const fixture=await Bun.file(resolve(process.env.SEMIO_PROOF_ACTIVITY_SOURCE??process.cwd(),"🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧪️tests/🧫️fixtures/🧭️journeys/🔣️.json")).json(),cases=fixture.agentActivity.routes,base=join(ticket,"🗑️generated"),root=mkdtempSync(join(base,"observer-"));
const within=(p:string)=>{if([...p].reduce((n,c)=>n+(c.codePointAt(0)!>65535?2:1),0)>256)throw Error("path limit");return p;};
const original=process.cwd();process.chdir(root);
const instance="proof",key=Bun.hash.xxHash3(`${root}\0${instance}`).toString(16).padStart(16,"0"),identity=statSync(root,{bigint:true});
const dir=within(join(root,".🧬semio/🦑️repo/⚡️cache/🎛️dashboard/instances",instance));mkdirSync(dir,{recursive:true});
writeFileSync(within(join(root,"package.json")),JSON.stringify({workspaces:[]}));writeFileSync(within(join(root,"📋️project.json")),JSON.stringify({name:"observer-fixture",targets:{}}));writeFileSync(within(join(root,"fixture_test.go")),"package fixture\n");
writeFileSync(within(join(dir,"daemon.endpoint")),JSON.stringify({version:1,workspace:{key,device:String(identity.dev),index:String(identity.ino)},endpoint:"activity.sock"}));
const sessionSource=process.env.SEMIO_PROOF_ACTIVITY_SESSION_SOURCE??(process.platform==="linux"&&Bun.file("/observer/held").size===1?"/observer/authority":undefined);
if(sessionSource){
 const relative="🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🗂️registry/🔣️.json";
 const launcher=readFileSync(join(sessionSource,relative));
 const language=JSON.parse(launcher.toString()).language.protocol;
 for(const [name,bytes] of [[relative,launcher],[language,readFileSync(join(sessionSource,language))]] as const){
  const destination=within(join(root,name));mkdirSync(dirname(destination),{recursive:true});writeFileSync(destination,bytes);
 }
}
const environment={...process.env,SEMIO_LANGUAGE:"en",SEMIO_DASHBOARD_INSTANCE:instance,SEMIO_WORKSPACE_ROOT:root,SEMIO_AGENT_SESSION_DIRECTORY:join(root,"agents")};
delete environment.SEMIO_AGENT_SESSION;
delete environment.SEMIO_RUN_ID;
delete environment.SEMIO_RUN_DIRECTORY;
const records:any[]=[],clients=new Set<any>();
let holdPong=false,pendingPong:(()=>void)|undefined;
const frame=(value:unknown)=>{const body=Buffer.from(JSON.stringify(value)),result=Buffer.alloc(5+body.length);result.writeUInt32LE(body.length+1,0);result[4]=1;body.copy(result,5);return result;};
const server=createServer(socket=>{
 clients.add(socket);socket.on("close",()=>clients.delete(socket));socket.write(frame({type:"attached",daemon_pid:process.pid,protocol:5,build_id:"fixture"}));
 let buffer=Buffer.alloc(0);
 socket.on("data",data=>{
  buffer=Buffer.concat([buffer,data]);
  while(buffer.length>=4){
   const length=buffer.readUInt32LE(0);if(buffer.length<4+length)break;
   const chunk=buffer.subarray(4,4+length);buffer=buffer.subarray(4+length);
   if(chunk[0]!==1)continue;
   const message=JSON.parse(chunk.subarray(1).toString());
   if(message.type==="observe_agent_job")records.push(message);
   if(message.type==="ping"){
    const pong=()=>socket.write(frame({type:"pong"}));
    if(holdPong){holdPong=false;pendingPong=pong;}
    else pong();
   }
  }
 });
});
await new Promise<void>((ok,fail)=>{server.once("error",fail);server.listen("activity.sock",()=>ok());});
const wait=(ms:number)=>new Promise(resolve=>setTimeout(resolve,ms));
try{
 for(const row of cases){
  const marker=`activity_${row.id}`,args=row.args.map((x:string)=>x.replaceAll("{root}",root));records.length=0;
  const child=Bun.spawn([repo,...args],{cwd:root,env:environment,stdin:"pipe",stdout:"pipe",stderr:"inherit"});
  const writer=child.stdin;writer.write(JSON.stringify({jsonrpc:"2.0",id:1,method:"initialize",params:{protocolVersion:"2025-03-26",capabilities:{},clientInfo:{name:"activity-proof",version:"1"}}})+"\n");writer.write(JSON.stringify({jsonrpc:"2.0",method:"notifications/initialized"})+"\n");writer.write(JSON.stringify({jsonrpc:"2.0",id:2,method:"tools/call",params:{name:"test_file",arguments:{files:["fixture_test.go"],dry_run:true,language:"en",agent:marker}}})+"\n");
  const timeout=setTimeout(()=>child.kill("SIGKILL"),15000);
  const lines=child.stdout.getReader(),decoder=new TextDecoder();
  let output="",result:any;
  try {
   while(!result){
    const next=await lines.read();
    if(next.done)break;
    output+=decoder.decode(next.value,{stream:true});
    const messages=output.split("\n");
    output=messages.pop()!;
    for(const line of messages){
     if(!line.trim())continue;
     const message=JSON.parse(line);
     if(message.id===2)result=message;
    }
   }
  const operationExit=result?.result?.structuredContent?.exitCode,agent=result?.result?.structuredContent?.agent?.id;
  const matching=()=>records.filter(x=>x.job?.tool==="test_file"&&x.job.agent===agent&&x.job.id.startsWith(`a-${child.pid.toString(16)}-`));
  for(let n=0;n<40&&!matching().some(x=>x.job.status==="finished");n++)await wait(50);
  writer.end();const exit=await child.exited,found=matching();
  const events=found.map(x=>({id:x.job.id,agent:x.job.agent,status:x.job.status,sequence:x.job.sequence,exit_code:x.job.exit_code,workspace:x.workspace,tool:x.job.tool}));
  const terminal=events.at(-1),start=events.length===2?events[0]:undefined;
  const match=!!terminal&&events.length<=2&&events.every(x=>x.workspace===key&&x.id===terminal.id)
   &&terminal.status==="finished"&&terminal.sequence===2&&terminal.exit_code===operationExit
   &&(events.length===1||start?.status==="running"&&start.sequence===1);
  const expected=!(historical&&row.id==="domain");
  console.log(JSON.stringify({case:row.id,exit,reply:!!result,operationExit,agent,events,expected}));
  if(exit!==0||operationExit!==2||typeof agent!=="string"||sessionSource!==undefined&&agent!==marker||match!==expected||(!expected&&events.length!==0))throw Error(`${row.id} receipt ${match} expected ${expected}`);
  } finally {
   clearTimeout(timeout);
   lines.releaseLock();
   if(child.exitCode===null){child.kill("SIGKILL");await child.exited;}
  }

 }

 if(process.platform==="linux"&&Bun.file("/observer/held").size===1){
  const policy="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/";
  const suite="🧰️framework/🔨️modules/🏃️process/🧪️testing/🗂️suites/🧬️schema/🔣️.json";
  const law=JSON.parse(readFileSync(join(sessionSource!,policy,"🔣️.json"),"utf8"));
  for(const name of [suite,policy+"🔣️.json",policy+"🧬️schema/🔣️.json",policy+"📖️texts/🔣️.json",...law.tables.map((row:{table:string})=>row.table)]){
   const destination=within(join(root,name));mkdirSync(dirname(destination),{recursive:true});writeFileSync(destination,readFileSync(join(sessionSource!,name)));
  }
  writeFileSync(join(root,"go.mod"),"module example.test/activity\n");
  writeFileSync(join(root,"fixture_test.go"),'package fixture\nimport "testing"\nfunc TestFixture(t *testing.T) {}\n');
  const ready=join(root,"held.ready"),release=join(root,"held.release");
  const child=Bun.spawn(["/probe","--held-observer",ready,release,"--json","mcp","--repo",root],{cwd:root,env:environment,stdin:"pipe",stdout:"pipe",stderr:"inherit"});
  const writer=child.stdin,results=new Map<number,any>();
  const send=(request:unknown)=>writer.write(JSON.stringify(request)+"\n");
  const call=(id:number,agent:string)=>send({jsonrpc:"2.0",id,method:"tools/call",params:{name:"test_file",arguments:{files:["fixture_test.go"],dry_run:true,language:"en",agent}}});
  const capture=(async()=>{
   let buffered="";const decode=new TextDecoder();
   for await(const bytes of child.stdout){
    buffered+=decode.decode(bytes,{stream:true});
    const rows=buffered.split("\n");buffered=rows.pop()!;
    for(const text of rows){const row=JSON.parse(text);if(row.id!==undefined)results.set(row.id,row);}
   }
  })();
  const until=async<T>(take:()=>T|undefined,ms:number):Promise<T>=>{
   const due=performance.now()+ms;while(performance.now()<due){const result=take();if(result!==undefined)return result;await wait(5);}
   throw Error("held MCP observer deadline");
  };
  records.length=0;
  try{
   send({jsonrpc:"2.0",id:10,method:"initialize",params:{protocolVersion:"2025-03-26",capabilities:{},clientInfo:{name:"held-activity-proof",version:"1"}}});
   await until(()=>results.get(10),3000);
   send({jsonrpc:"2.0",method:"notifications/initialized"});
   holdPong=true;call(11,"activity_held");
   const running=await until(()=>pendingPong!==undefined&&Bun.file(ready).size>0?records.find(row=>row.job?.tool==="test_file"&&row.job.status==="running"):undefined,4000);
   if(running.workspace!==key||running.job.sequence!==1||results.has(11))throw Error("actual held job did not publish Running before release");
   call(12,"activity_coalesced");
   const quick=await until(()=>results.get(12)?.result?.structuredContent,650);
   const sendPong=pendingPong;pendingPong=undefined;sendPong!();
   if(quick.exitCode!==0||quick.data?.files?.[0]?.runner!=="go-test"||results.has(11)||records.some(row=>row.job.id!==running.job.id))throw Error("second job escaped held observation sender");
   const second=await until(()=>records.find(row=>row.job.id!==running.job.id&&row.job.status==="finished"),2000);
   if(second.workspace!==key||second.job.agent!==quick.agent.id||quick.agent.id!=="activity_coalesced"||second.job.sequence!==2||second.job.exit_code!==quick.exitCode||
    records.some(row=>row.job.id===second.job.id&&row.job.status==="running"))throw Error("controlled latest-state observation did not coalesce");
   writeFileSync(release,"release");
   const first=await until(()=>results.get(11)?.result?.structuredContent,4000);
   const terminal=await until(()=>records.find(row=>row.job.id===running.job.id&&row.job.status==="finished"),2000);
   if(first.exitCode!==0||first.data?.files?.[0]?.runner!=="go-test"||terminal.workspace!==key||terminal.job.agent!==first.agent.id||terminal.job.sequence!==2||
    terminal.job.exit_code!==first.exitCode||first.agent.id!=="activity_held"||running.job.agent!==first.agent.id)throw Error("held MCP operation terminal receipt differs");
   writer.end();if(await child.exited!==0)throw Error("held MCP tracer did not exit cleanly");await capture;
   console.log(JSON.stringify({case:"held-and-coalesced",running:running.job.sequence,finished:terminal.job.sequence,coalesced:second.job.sequence,sameSession:true}));
  }finally{
   holdPong=false;pendingPong?.();pendingPong=undefined;
   if(child.exitCode===null){writeFileSync(release,"release");writer.end();child.kill("SIGKILL");await child.exited;}
   await capture.catch(()=>undefined);
  }
 }
}finally{for(const socket of clients)socket.destroy();await new Promise<void>(done=>server.close(()=>done()));process.chdir(original);rmSync(root,{recursive:true,force:true});}
