/** 📮️ Trial of the courier stage beside today's native program: a hub, a worker whose courier turns run over its scratch checkout, and a second worker B. Started by `courier-trial.sh` inside its sandbox.
 * STAND-IN: the mesh verbs are not used. What the hub would fetch with the verb `read` from the worker, and ask other machines over the mesh, is read straight from the scratch checkouts. */
import {createHash} from "node:crypto";
import {chmodSync,copyFileSync,existsSync,mkdirSync,readdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {pathToFileURL} from "node:url";

const SWITCH="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🧩️change-group/📮️courier/🎚️switch/🔣️.json";
const CHANGE="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🧩️change-group";
const CASES=["a","a2","b","c"] as const,MODES=["observe","take"] as const;

async function trial(binary:string,S:string,chosen:readonly string[]):Promise<number>{
 const load=(path:string):Promise<any>=>import(pathToFileURL(join(S,"overlay",CHANGE,path)).href);
 const{courierWorkerTurnV1,courierStateV1}=await load("📮️courier/👷️worker/🟦️.ts"),{courierHubTurnV1,courierHubStateV1,courierTakesV1}=await load("📮️courier/🗄️hub/🟦️.ts"),{courierGitV1,courierHubPortsV1}=await load("📮️courier/🔌️adapters/🟦️.ts"),{journalIndexV1}=await load("📇️journal-index/🟦️.ts");
 const{typescriptFactsV1}=await import(pathToFileURL(join(S,"overlay",CHANGE,"../🧩️missing-half/🔌️adapters/🟦️.ts")).href),{COURIER_POLICY_V1}=await load("📮️courier/🟦️.ts");
 const store=join(S,"store"),sha=(text:string):string=>createHash("sha256").update(text).digest("hex"),sleep=(milliseconds:number)=>Bun.sleep(milliseconds);
 const read=(file:string):string|undefined=>{try{return readFileSync(file,"utf8");}catch{return undefined;}};
 const put=(root:string,path:string,text:string):void=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};
 for(const folder of ["home","hub","w","b","shim","store/v1/native/darwin-aarch64/x"])mkdirSync(join(S,folder),{recursive:true});
 const program=join(store,"v1/native/darwin-aarch64/x/repo");copyFileSync(binary,program);chmodSync(program,0o755);
 const raw=readFileSync(program),digest=createHash("sha256").update("scratch").digest("hex"),code=join(store,"v1/bootstrap/code",digest);
 mkdirSync(join(code,"files/bin"),{recursive:true});copyFileSync(program,join(code,"files/bin/repo-darwin-aarch64"));
 writeFileSync(join(code,"sealed.json"),JSON.stringify({createdMs:1,digest,moduleRoot:"m",version:1,files:[{bytes:raw.length,executable:true,path:"bin/repo-darwin-aarch64",sha256:createHash("sha256").update(raw).digest("hex")}]}));
 writeFileSync(join(S,"shim/git"),`#!/bin/sh\nif [ -e ${S}/slow ]; then case " $* " in *" log "*|*" rev-list "*|*" cat-file "*|*" ls-tree "*) exec /bin/sleep 15;; esac; fi\nexec /usr/bin/git "$@"\n`);chmodSync(join(S,"shim/git"),0o755);
 const env={HOME:join(S,"home"),PATH:"/usr/bin:/bin",TMPDIR:S},envOf=(who:string)=>who==="w"?{...env,PATH:`${join(S,"shim")}:/usr/bin:/bin`}:env;
 console.log(`program ${createHash("sha256").update(raw).digest("hex").slice(0,8)}`);
 const run=(command:readonly string[],cwd:string):void=>{const done=Bun.spawnSync([...command],{cwd,env,stdout:"pipe",stderr:"pipe",timeout:60_000});if(done.exitCode!==0)throw new Error(`${command.slice(0,4).join(" ")}: ${done.stderr.toString().slice(-300)}`);};
 const names=CASES.flatMap(kind=>MODES.flatMap(mode=>[false,true].map(courier=>`${kind}-${mode}-${courier?"courier":"control"}`)));
 for(const who of ["hub","w","b"]){
  const root=join(S,who),git=(...words:string[])=>run(["/usr/bin/git","-C",root,"-c","user.name=t","-c","user.email=t@t","-c","commit.gpgsign=false","-c","core.hooksPath=/dev/null",...words],root);
  put(root,".gitignore",".cache/\n🧰️framework/\n🗑️generated/\n");put(root,"src/index.ts",names.map((name,at)=>`import "./new/${name}.ts";`).join("\n")+"\n");
  git("init","-q");git("add","-A");git("commit","-qm","seed");
 }
 run([program,"--language=en","replica","seed","--group","g1","--origin","g1-server","--store",store,"--worktree",join(S,"hub")],S);
 for(const who of ["w","b"])run([program,"--language=en","replica","join","--group","g1","--origin",`g1-${who}`,"--store",store,"--worktree",join(S,who)],S);

 const daemons=new Map<string,ReturnType<typeof Bun.spawn>>();
 const start=(who:string):void=>{if(!daemons.has(who)){const child=Bun.spawn([program,"--language=en","replica","run","--worktree",join(S,who),"--store",store],{cwd:S,env:envOf(who),stdout:Bun.file(join(S,`${who}-${Date.now()}.log`)),stderr:"ignore"});daemons.set(who,child);}};
 const stop=async(who:string):Promise<void>=>{const child=daemons.get(who);if(!child)return;daemons.delete(who);child.kill("SIGTERM");const timer=setTimeout(()=>child.kill("SIGKILL"),20_000);await child.exited;clearTimeout(timer);};
 const origins:Readonly<Record<string,string>>={hub:"g1-server",w:"g1-w",b:"g1-b"};
 const puts=(who:string,path:string):string[]=>{const folder=join(store,"v1/origins",origins[who]!,"segments");if(!existsSync(folder))return [];return readdirSync(folder).sort().flatMap(name=>(read(join(folder,name))??"").split("\n")).flatMap(line=>{try{const event=JSON.parse(line) as {path?:string;sha256?:string};return event.path===path?[event.sha256??"delete"]:[];}catch{return [];}});};
 const until=async(condition:()=>boolean,limit:number):Promise<boolean>=>{for(const begun=Date.now();Date.now()-begun<limit;await sleep(100))if(condition())return true;return false;};
 const blob=(text:string):boolean=>existsSync(join(store,"v1/blobs",sha(text).slice(0,2),sha(text)));
 const lost=(path:string):string[]=>{const base=join(S,"w/.cache/f/lost"),name=path.split("/").at(-1)!;if(!existsSync(base))return [];return readdirSync(base,{recursive:true,encoding:"utf8"}).filter(file=>file.endsWith(`/${name}`)).map(file=>read(join(base,file))!);};

 const quietNow=():number=>Date.now()+COURIER_POLICY_V1.quietMilliseconds+10_000;
 const workerState=courierStateV1(),said:string[]=[];
 const workerTurn=async(paths:readonly string[],nowMs:number=quietNow()):Promise<void>=>{
  const root=join(S,"w"),gitPorts=courierGitV1(root);
  await courierWorkerTurnV1({root,store,origin:"g1-w",say:(line:{en:string})=>said.push(line.en),takes:()=>courierTakesV1(root),facts:typescriptFactsV1,journal:journalIndexV1(store,{horizonMs:COURIER_POLICY_V1.journalHorizonMilliseconds}),untracked:(found:readonly string[])=>gitPorts.untracked(found)},workerState,paths,nowMs);
 };
 const hubTurn=async():Promise<readonly {path:string;verdict:string;reason:string}[]>=>{
  const root=join(S,"hub"),judged:{path:string;verdict:string;reason:string}[]=[];
  const fileOf=(who:string,path:string):Buffer|null=>{try{return readFileSync(join(S,who,path));}catch{return null;}};
  const ports={...courierHubPortsV1(root,store,"g1-server",()=>{},()=>{}),
   worker:async(_machine:string,paths:readonly string[])=>new Map(paths.map(path=>[path,fileOf("w",path)])),
   mesh:async(paths:readonly string[])=>[{machine:"g1-b",files:new Map(paths.map(path=>{const found=fileOf("b",path);return [path,found===null?null:createHash("sha256").update(found).digest("hex")];}))}],
   notify:async()=>"sent",record:()=>{}};
  for(const row of await courierHubTurnV1(ports,courierHubStateV1(),Date.now(),1_000))judged.push(row);
  return judged;
 };

 type Row=Readonly<{case:string;mode:string;courier:string;hub:string;w:string;blob:string;lost:string;sent:string;b:string;ok:string}>;
 const rows:Row[]=[];
 try{
  start("hub");start("w");start("b");await sleep(4000);
  for(const mode of MODES){
   put(join(S,"hub"),SWITCH,JSON.stringify({mode}));put(join(S,"w"),SWITCH,JSON.stringify({mode}));
   for(const kind of CASES.filter(found=>chosen.includes(found))){
    const controlled:Record<string,string>={};
    for(const courier of [false,true]){
     if(!courier&&kind!=="a"&&kind!=="a2")continue;
     const path=`src/new/${kind}-${mode}-${courier?"courier":"control"}.ts`,tag=`${kind} ${mode} ${courier}`;
     const v1=`export const author="${tag} first";\n`,v2=`export const author="${tag} second";\n`,other=`export const other="${tag} B first";\n`,later=`export const other="${tag} B second";\n`;
     const label=(text:string|undefined):string=>text===undefined?"none":text===v1?"author v1":text===v2?"author v2":text===other?"B first":text===later?"B second":"other text";
     const verdicts:string[]=[];
     const judge=async():Promise<void>=>{for(const row of await hubTurn())if(row.path===path)verdicts.push(row.verdict);};
     const w=join(S,"w");
     let stored="-";
     rmSync(join(S,"slow"),{force:true});start("w");await sleep(1500);
     if(kind==="a"||kind==="b")await stop("w");
     if(kind==="a2"||kind==="c")writeFileSync(join(S,"slow"),"");
     put(w,path,v1);
     if(kind==="a2"||kind==="c"){await until(()=>blob(v1),20_000);stored=blob(v1)?"by the daemon":"no";}
     if(courier)await workerTurn([path]);
     if(kind==="a"||kind==="a2"){
      put(join(S,"b"),path,other);await until(()=>puts("b",path).includes(sha(other)),30_000);
      if(courier){await workerTurn([]);await judge();await workerTurn([]);}
      if(kind==="a")stored=blob(v1)?"YES":"no";
      start("w");await sleep(9000);if(courier)await workerTurn([]);
      const afterFirst=label(read(join(w,path)));
      put(join(S,"b"),path,later);await until(()=>puts("b",path).includes(sha(later)),30_000);await sleep(9000);
      if(courier){await workerTurn([]);await sleep(3000);await workerTurn([]);}
      const outcome=`${afterFirst} / ${label(read(join(w,path)))}`;
      controlled[courier?"courier":"control"]=outcome;
      const good=!courier||outcome===controlled.control&&(kind!=="a"||stored==="no");
      rows.push({case:kind,mode,courier:courier?"yes":"no",hub:verdicts.join(",")||"-",w:outcome,blob:stored,lost:[...new Set(lost(path).map(label))].join(", ")||"nothing",sent:[...new Set(puts("w",path).map(found=>found===sha(v1)?"author v1":"other"))].join(", ")||"nothing",b:label(read(join(S,"b",path))),ok:courier?good?"ok":"DIFFERS":""});
     }else{
      if(kind==="b"){
       put(w,path,v2);await judge();
       const early=label(read(join(S,"hub",path)));
       await workerTurn([path]);await judge();await sleep(mode==="take"?9000:1000);
       stored=`${blob(v1)?"v1 YES":"v1 no"}, ${blob(v2)?"v2 yes":"v2 no"}`;
       const hubFile=label(read(join(S,"hub",path)));
       const good=early==="none"&&(mode==="take"?hubFile==="author v2"&&!blob(v1):hubFile==="none"&&!blob(v1)&&!blob(v2));
       rows.push({case:kind,mode,courier:"yes",hub:verdicts.join(",")||"-",w:label(read(join(w,path))),blob:stored,lost:lost(path).length?"something":"nothing",sent:puts("w",path).length?"something":"nothing",b:`hub ${hubFile}, B ${label(read(join(S,"b",path)))}`,ok:good?"ok":"DIFFERS"});
       start("w");await sleep(6000);
      }else{
       await judge();await sleep(1000);if(mode==="take")await until(()=>read(join(S,"b",path))===v1,90_000);
       rmSync(join(S,"slow"),{force:true});await sleep(8000);
       await workerTurn([]);await workerTurn([],quietNow()+COURIER_POLICY_V1.settleMilliseconds+10_000);await workerTurn([],quietNow()+2*COURIER_POLICY_V1.settleMilliseconds+20_000);
       const hubFile=label(read(join(S,"hub",path))),open=(JSON.parse(read(join(w,".cache/f/courier/worker.json"))??'{"entries":{}}') as {entries:Record<string,unknown>}).entries[path]!==undefined,sent=puts("w",path);
       const good=mode==="take"?hubFile==="author v1"&&label(read(join(S,"b",path)))==="author v1"&&label(read(join(w,path)))==="author v1"&&lost(path).length===0&&!open&&sent.length===0:!verdicts.includes("created")&&label(read(join(w,path)))==="author v1"&&lost(path).length===0;
       rows.push({case:kind,mode,courier:"yes",hub:verdicts.join(",")||"-",w:label(read(join(w,path))),blob:stored,lost:lost(path).length?"something":"nothing",sent:`${sent.length?"its own put":"nothing"}, courier entry ${open?"open":"closed"}`,b:`hub ${hubFile}, B ${label(read(join(S,"b",path)))}`,ok:good?"ok":"DIFFERS"});
      }
     }
     console.log(`  done ${kind} ${mode} ${courier?"courier":"control"}`);
    }
   }
  }
 }catch(error){rows.push({case:"-",mode:"-",courier:"-",hub:"-",w:`stopped: ${(error as Error).message.slice(0,200)}`,blob:"-",lost:"-",sent:"-",b:"-",ok:"DIFFERS"});}
 finally{for(const child of daemons.values())child.kill("SIGKILL");await Promise.all([...daemons.values()].map(child=>child.exited));console.log("daemons ended");}
 const head:Row={case:"case",mode:"mode",courier:"courier",hub:"hub verdicts",w:"worker's file (a: after B's first / second)",blob:"author's text in v1/blobs",lost:"worker lost/",sent:"worker sent",b:"B / hub file",ok:""},keys=Object.keys(head) as (keyof Row)[];
 const widths=keys.map(key=>Math.max(...[head,...rows].map(row=>row[key].length)));
 for(const row of [head,...rows])console.log(keys.map((key,at)=>row[key].padEnd(widths[at]!)).join("  ").trimEnd());
 console.log("The verb `read` and the mesh questions are a STAND-IN: the scratch checkouts are read directly.");
 for(const line of [...new Set(said)].slice(0,6))console.log("courier said:",line.slice(0,220));
 return rows.some(row=>row.ok==="DIFFERS")?1:0;
}

if(import.meta.main)process.exit(await trial(process.argv[2]!,process.argv[3]!,process.argv[4]?.split(",")??CASES));
