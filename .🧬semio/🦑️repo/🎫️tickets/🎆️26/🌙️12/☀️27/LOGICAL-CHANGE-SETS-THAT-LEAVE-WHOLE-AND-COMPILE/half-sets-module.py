"""🧩️ Builds half-sets-stage from half-arrival-stage: the same rules, texts and vectors as a module of their own (🔨️modules/🧩️half-sets) with an entry that only the hub starts. No live file changes and no running service imports it."""
import json,os,shutil
L=os.path.expanduser("~/.local/share/semio/");M="🧰️framework/🛍️products/🦑️repo/🔨️modules/";A=L+"half-arrival-stage/tree/"+M+"🤝️shared-worktree/🧩️change-group/🛬️arrival/";N=M+"🧩️half-sets/";D=L+"half-sets-stage/";B={}
shutil.rmtree(D,ignore_errors=True)
def put(p,t):
    q=D+"tree/"+N+p;os.makedirs(os.path.dirname(q),exist_ok=True);open(q,"w",encoding="utf8").write(t);B[N+p]=None;assert not os.path.exists("/Users/ueli/Documents/semio/"+N+p)
read=lambda p:open(A+p,encoding="utf8").read()
def swap(t,*pairs):
    for a,b in pairs:assert t.count(a)==1,(t.count(a),a);t=t.replace(a,b)
    return t
S="../🤝️shared-worktree/"
put("🟦️.ts",swap(read("🧩️half/🟦️.ts"),('"../../../🚧️boundary/🟦️.ts"',f'"{S}🚧️boundary/🟦️.ts"'),('"../../../🧩️missing-half/🟦️.ts"',f'"{S}🧩️missing-half/🟦️.ts"'),('"../📒️journal/🟦️.ts"',f'"{S}🧩️change-group/🛬️arrival/📒️journal/🟦️.ts"'),("@see ../🔌️adapters/🟦️.ts","@see ./🔌️adapters/🟦️.ts")))
put("📖️texts/🔣️.json",read("🧩️half/📖️texts/🔣️.json"));put("🎚️switch/🔣️.json",read("🧩️half/🎚️switch/🔣️.json"));put("🧪️tests/🐍️.py",read("🧩️half/🧪️tests/🐍️.py"));put("🧪️tests/🧫️fixtures/🔣️.json",read("🧩️half/🧪️tests/🧫️fixtures/🔣️.json"))
put("🧬️schema/🔣️.json",swap(read("🧩️half/🧬️schema/🔣️.json"),("🤝️shared-worktree/🧩️change-group/🛬️arrival/🧩️half/🎚️switch","🧩️half-sets/🎚️switch"),('"completeMilliseconds": 60000,','"tickMilliseconds": 15000,\n    "lateMilliseconds": 600000,\n    "horizonMilliseconds": 604800000,\n    "staleMilliseconds": 180000,\n    "completeMilliseconds": 60000,')))
old=read("🔌️adapters/🟦️.ts");i=old.index("const textOf=(file");j=old.index("/** ♾️ Runs a pass every");ports=old[i:j].rstrip()+"\n"
put("🔌️adapters/🟦️.ts",'''/** 🔌️ The look for half-sent changes on the hub: the journals, the contents of the store, the names on the sender's disk, the agent mesh and the loop with its sign of life. No service imports this file, so a change here restarts nothing on any machine.
 * @see ../🏃️run/📜️script.ts */
import {appendFileSync,existsSync,mkdirSync,readFileSync,renameSync,statSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {agentMeshPortsV1,sendKeyedAgentMessageV1} from "../../📮️agent-mesh/🛰️service/🟦️.ts";
import {arrivalJournalV1} from "../../🤝️shared-worktree/🧩️change-group/🛬️arrival/📒️journal/🟦️.ts";
import {blobPathV1} from "../../🤝️shared-worktree/📒️journal/🟦️.ts";
import {HALF_POLICY_V1,halfPassV1,halfTakeV1,type HalfOpenV1,type HalfPortsV1,type HalfRowV1,type HalfStateV1} from "../🟦️.ts";
import texts from "../📖️texts/🔣️.json";

'''+ports+'''
export type HalfEndV1="stopped"|"not-the-hub"|"already-running";

/** ♾️ Runs a look every `tickMilliseconds` on the hub until the signal aborts; ends at once on every other machine and while another process of it gives a fresh sign of life. */
export async function runHalfSetsV1(root:string,signal:AbortSignal,say:(line:Readonly<{en:string;de:string}>)=>void,ports?:HalfPortsV1):Promise<HalfEndV1>{
 let machine:{originId?:string;storeRoot?:string}={};
 try{machine=JSON.parse(readFileSync(join(root,".cache","f","machine.json"),"utf8")) as typeof machine;}catch{}
 const{originId,storeRoot}=machine;
 if(!originId?.endsWith("-server")||!storeRoot)return "not-the-hub";
 const folder=join(root,"🗑️generated","half-sets"),logFile=join(folder,`${originId}.jsonl`),beatFile=join(folder,`${originId}.beat.json`),stateFile=join(root,".cache","f","groups","half-sets.json"),startedMs=Date.now();
 try{const beat=JSON.parse(readFileSync(beatFile,"utf8")) as {pid?:number;atMs?:number};if(beat.pid!==process.pid&&startedMs-(beat.atMs??0)<HALF_POLICY_V1.staleMilliseconds)return "already-running";}catch{}
 const write=(file:string,value:unknown):void=>{try{mkdirSync(dirname(file),{recursive:true});writeFileSync(`${file}.tmp`,JSON.stringify(value));renameSync(`${file}.tmp`,file);}catch{}};
 const bound=ports??halfPortsV1(root,storeRoot,originId,row=>{mkdirSync(folder,{recursive:true});appendFileSync(logFile,`${JSON.stringify(row)}\\n`);}),journal=arrivalJournalV1(storeRoot,HALF_POLICY_V1.horizonMilliseconds),halves:HalfStateV1=new Map();
 try{for(const open of JSON.parse(readFileSync(stateFile,"utf8")) as HalfOpenV1[])halves.set(open.path,open);}catch{}
 let passes=0,failed:string|null=null;
 while(!signal.aborted){
  const from=Date.now(),before:string|null=failed;
  try{halfTakeV1(halves,await journal.read(startedMs-HALF_POLICY_V1.lateMilliseconds,signal),bound);await halfPassV1(bound,halves,signal);failed=null;}
  catch(error){if(signal.aborted)break;failed=String((error as Error).message).slice(0,300);if(failed!==before)say({en:texts.failed.en.replace("{reason}",failed),de:texts.failed.de.replace("{reason}",failed)});}
  write(stateFile,[...halves.values()]);
  write(beatFile,{version:1,pid:process.pid,startedMs,atMs:Date.now(),passes:++passes,passMs:Date.now()-from,mode:bound.tells()?"tell":"observe",error:failed,halves:[...halves.values()].filter(open=>open.judged).length});
  if(signal.aborted)break;
  await new Promise<void>(done=>{const end=():void=>{clearTimeout(timer);signal.removeEventListener("abort",end);done();},timer=setTimeout(end,HALF_POLICY_V1.tickMilliseconds);signal.addEventListener("abort",end,{once:true});});
 }
 return "stopped";
}
''')
put("🏃️run/📜️script.ts",'''/** 📜️ Starts the look for half-sent changes on the hub and runs until it is ended: `📜️script.ts <repository root>`. Exit code 3 on a machine that is not the hub, 4 while it already runs. Nothing starts it by itself.
 * @see ../🔌️adapters/🟦️.ts `runHalfSetsV1` */
import {resolve} from "node:path";
import {runHalfSetsV1} from "../🔌️adapters/🟦️.ts";

if(import.meta.main){
 const stop=new AbortController();
 for(const name of ["SIGINT","SIGTERM"] as const)process.once(name,()=>stop.abort());
 const end=await runHalfSetsV1(resolve(process.argv[2]??process.cwd()),stop.signal,line=>console.error(`${line.en} / ${line.de}`));
 process.exit(end==="stopped"?0:end==="not-the-hub"?3:4);
}
''')
t=swap(read("🧩️half/🧪️tests/🟦️.test.ts"),('"../../🔌️adapters/🟦️.ts"','"../🔌️adapters/🟦️.ts"'),('"../../📒️journal/🟦️.ts"','"../../🤝️shared-worktree/🧩️change-group/🛬️arrival/📒️journal/🟦️.ts"'),("import {halfHasV1} from","import {halfHasV1,runHalfSetsV1} from"),("import {mkdtempSync,rmSync,writeFileSync}","import {existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync}"))
put("🧪️tests/🟦️.test.ts",t.rstrip()+'''

const checkout=(originId:string):string=>{
 const root=mkdtempSync(join(tmpdir(),"half-sets-"));scratch.push(root);
 mkdirSync(join(root,".cache","f"),{recursive:true});mkdirSync(join(root,"store","v1","origins","g1-m21","segments"),{recursive:true});
 writeFileSync(join(root,".cache","f","machine.json"),JSON.stringify({originId,storeRoot:join(root,"store")}));
 return root;
};

test("a machine that is not the hub ends at once and writes nothing",async()=>{
 const root=checkout("g1-m21");
 expect([await runHalfSetsV1(root,new AbortController().signal,()=>{}),existsSync(join(root,"🗑️generated"))]).toEqual(["not-the-hub",false]);
});

test("on the hub the loop reads the journals, gives a sign of life, and a second one steps back",async()=>{
 const root=checkout("g1-server"),stop=new AbortController(),w=world(),now=Date.now(),beatFile=join(root,"🗑️generated","half-sets","g1-server.beat.json");
 w.contents.set("sha a",A);
 const put={version:1,hlc:`${now-120_000}-000000-g1-m21`,operation:"put",path:"s/a.ts",sha256:"sha a",base:null};
 writeFileSync(join(root,"store","v1","origins","g1-m21","segments","0.jsonl"),`${JSON.stringify(put)}\\n`);
 const running=runHalfSetsV1(root,stop.signal,()=>{},{...w.port(now),now:Date.now});
 while(!existsSync(beatFile))await Bun.sleep(5);
 const beat=JSON.parse(readFileSync(beatFile,"utf8")) as {passes:number;halves:number;error:string|null;pid:number};
 writeFileSync(beatFile,JSON.stringify({...beat,pid:beat.pid+1,atMs:Date.now()}));
 expect([beat.passes,beat.halves,beat.error,w.rows.map(row=>row.state),await runHalfSetsV1(root,new AbortController().signal,()=>{})]).toEqual([1,1,null,["half"],"already-running"]);
 stop.abort();
 expect(await running).toBe("stopped");
},20_000);

test("no source of the repository outside this module names it, so no service has it in its list",()=>{
 const own=resolve(import.meta.dir,".."),modules=resolve(own,".."),name=own.slice(own.lastIndexOf(sep)+1),found:string[]=[];
 const walk=(folder:string):void=>{for(const entry of readdirSync(folder,{withFileTypes:true})){const path=join(folder,entry.name);if(path===own||["node_modules","🗑️generated","📤️dist","target","dist"].includes(entry.name))continue;if(entry.isDirectory())walk(path);else if(/\\.(?:ts|tsx|mjs|js)$/u.test(entry.name)&&readFileSync(path,"utf8").includes(`${name}/`))found.push(path);}};
 walk(modules);
 expect(found).toEqual([]);
},30_000);
''')
p=D+"tree/"+N+"🧪️tests/🟦️.test.ts";t=open(p,encoding="utf8").read()
t=swap(t,('import {join} from "node:path";','import {join,resolve,sep} from "node:path";'),("return{live,rows,told,","return{port:ports,live,rows,told,"));open(p,"w",encoding="utf8").write(t)
json.dump({"version":1,"id":"half-sets","lane":"agent","title":"The hub names half-sent changes and tells their author: a module of its own that no service loads","after":[],"bases":B,"deletes":[]},open(D+"stage.json","w"),ensure_ascii=False,indent=1);print(len(B),"files")
