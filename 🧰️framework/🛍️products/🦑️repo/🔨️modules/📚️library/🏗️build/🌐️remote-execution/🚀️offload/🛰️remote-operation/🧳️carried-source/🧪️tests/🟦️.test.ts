/** 🧳️ Contract: a folder is carried by content (rows, packs and command lines equal the independent Python oracle), only missing blobs are sent, a worker lane holds exactly the files of the manifest whatever it held before, takes equal files from its checkout, and refuses damaged blobs, foreign paths and a busy lane. */
import{spawnSync}from"node:child_process";
import{createHash}from"node:crypto";
import{chmodSync,existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,statSync,symlinkSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{zstdCompressSync}from"node:zlib";
import{afterAll,expect,test}from"bun:test";
import remote from"../../🧬️schema/🔣️.json"with{type:"json"};
import type{RemoteExecutionContentV1}from"../../../../🗄️content/🟦️.ts";
import{remoteRunArgumentsV1}from"../../⌨️command/🟦️.ts";
import{remoteBudgetV1,remoteOperationProblemV1,remoteOperationTableV1,resolveRemoteOperationV1}from"../../📐️policy/🟦️.ts";
import{remoteRequestMemoryMegabytesV1}from"../../📏️measured/🟦️.ts";
import{createRemoteOperationsV1}from"../../👷️worker/🟦️.ts";
import{checkoutRunEnvironmentV1}from"../../../🔬️checkout-test/👷️worker/🟦️.ts";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import{carriedCargoArgumentsV1,carriedManifestTextV1,carriedPacksV1,carriedRowsTextV1,readCarriedManifestV1,sortCarriedRowsV1,type CarriedRowV1}from"../🟦️.ts";
import{carriedExcludedLinkV1,keepCarriedSourceV1,renewCarriedSourceV1,sendCarriedSourceV1}from"../📤️send/🟦️.ts";
import{receiveCarriedSourceV1}from"../📥️receive/🟦️.ts";
import vectors from"./🔣️.json"with{type:"json"};
import cargoRequest from"../../../../../⌨️command/🦀️cargo/📥️request/🧬️schema/🔣️.json"with{type:"json"};
import links from"./🔗️symlinks.json"with{type:"json"};

/** 🗂️ A lease registry of this file's own: a lease held for a while is written down there, never in the one of the user. */
const registry=mkdtempSync(join(tmpdir(),"semio-carried-registry-"));process.env.SEMIO_LEASE_REGISTRY_DIRECTORY=registry;afterAll(()=>rmSync(registry,{recursive:true,force:true}));
const sha=(data:string|Uint8Array)=>createHash("sha256").update(data).digest("hex"),signal=new AbortController().signal;
const rows=sortCarriedRowsV1(vectors.files.map(file=>({...file,sha256:sha(file.path)})));
const put=(root:string,files:Record<string,string>)=>{for(const[path,text]of Object.entries(files)){mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);}};
const tree=(root:string,at=""):Record<string,string>=>Object.assign({},...readdirSync(join(root,at),{withFileTypes:true}).map(entry=>{const path=at===""?entry.name:`${at}/${entry.name}`;return entry.isDirectory()?tree(root,path):{[path]:readFileSync(join(root,path),"utf8")};}));
function store(){
 const blobs=new Map<string,Uint8Array>(),writes:string[]=[],reads:string[]=[];
 const content={missing:async(_i:string,digests:readonly{hash:string;size:number}[])=>digests.filter(row=>!blobs.has(row.hash)),write:async(_i:string,digest:{hash:string},source:Uint8Array|AsyncIterable<Uint8Array>)=>{writes.push(digest.hash);blobs.set(digest.hash,source instanceof Uint8Array?Uint8Array.from(source):Buffer.concat(await Array.fromAsync(source)));},read:async(_i:string,digest:{hash:string})=>{reads.push(digest.hash);return blobs.get(digest.hash);}}as unknown as RemoteExecutionContentV1;
 return{blobs,writes,reads,content};
}
async function sandbox(run:(at:{root:string;source:string;checkout:string;ledger:string;lane:string;held:ReturnType<typeof store>;send:()=>ReturnType<typeof sendCarriedSourceV1>;receive:(request:Awaited<ReturnType<typeof sendCarriedSourceV1>>)=>ReturnType<typeof receiveCarriedSourceV1>})=>Promise<void>){
 const root=mkdtempSync(join(tmpdir(),"semio-carried-")),source=join(root,"source"),checkout=join(root,"checkout"),ledger=join(root,"ledger"),lane=join(root,"lane"),held=store();
 mkdirSync(source);mkdirSync(checkout);
 try{await run({root,source,checkout,ledger,lane,held,send:()=>sendCarriedSourceV1({source,ledger,content:held.content,instance:"i",signal}),receive:request=>receiveCarriedSourceV1({request,checkout,lane,content:held.content,instance:"i",signal})});}finally{rmSync(root,{recursive:true,force:true});}
}
const FILES={"Cargo.toml":"[workspace]\n","✏️s/🦀️.rs":"fn a(){}\n","✏️s/deep/b.rs":"fn b(){}\n","empty":""};

test("rows, packs and command lines equal the independent oracle",()=>{
 expect(spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dir,"🐍️.py"),"--check"]).status).toBe(0);
 expect(sha(carriedRowsTextV1(rows))).toBe(vectors.digest);
 for(const row of vectors.packs)expect(carriedPacksV1(rows,row).map(pack=>[pack.files,pack.content])).toEqual(row.expected);
 for(const row of vectors.commands)expect(carriedCargoArgumentsV1(row.arguments as never,"/lane/t",vectors.runner)).toEqual(row.expected);
});

test("suites narrow a test alone and exclude --tests, and every carried test runs every test program",()=>{
 const base={action:"test",configuration:"prototype",packages:"a",workspace:["."]},words=(extra:object)=>carriedCargoArgumentsV1({...base,...extra},"/lane/t",vectors.runner),table=remoteOperationTableV1(),resolved=(suites:string)=>resolveRemoteOperationV1(table,"cargo carried",{...base,suites}).ok;
 for(const action of ["check","build"])expect(()=>words({action,suites:"one"})).toThrow(`--suites names integration test targets and needs --action=test, not ${action} / --suites nennt`);
 expect(()=>words({suites:"one",tests:true})).toThrow("--suites and --tests exclude each other");
 expect(words({})).toContain("--no-fail-fast");
 expect(words({action:"check"})).not.toContain("--no-fail-fast");
 expect([resolved("a,b-2,c_3"),resolved(Array(16).fill("a").join(","))]).toEqual([true,true]);
 for(const suites of ["","a b","a,","--lib","a/b",Array(17).fill("a").join(",")])expect(resolved(suites)).toBe(false);
});

test("a filter of several names reaches the test program as words, and no limit cuts twelve long names",()=>{
 const table=remoteOperationTableV1(),names=(count:number,length:number)=>Array.from({length:count},(_,index)=>`n${index}_`.padEnd(length,"x")),asked=(filter:string)=>({action:"test",configuration:"prototype",packages:"a",filter,workspace:["."]});
 for(const list of [names(12,105),names(32,200)]){
  const filter=list.join(",");
  expect(resolveRemoteOperationV1(table,"cargo carried",asked(filter)).ok).toBe(true);
  expect(remoteOperationProblemV1("Request",{version:1,kind:"operation",nonce:"3".repeat(32),operation:{id:"cargo carried",arguments:asked(filter)},target:{kind:"worker",name:"g1-m04"},cut:{},language:"en",budget:{seconds:600,memoryMegabytes:2048}})).toBeUndefined();
  expect(carriedCargoArgumentsV1(asked(filter),"/lane/t",vectors.runner).slice(-list.length-1)).toEqual(["--",...list]);
 }
 for(const filter of [names(33,5).join(","),names(1,201)[0]!,"a,","a,,b","a b","-a"])expect(resolveRemoteOperationV1(table,"cargo carried",asked(filter)).ok).toBe(false);
});

test("a carried run never builds in a lane that another source left behind",()=>{
 for(const row of vectors.commands){const words=carriedCargoArgumentsV1(row.arguments as never,"/lane/t",vectors.runner),own=words.slice(0,words.indexOf("--"));expect(own.filter(word=>word===cargoRequest.definitions.Configuration.const.options.freshLane)).toHaveLength(1);expect(own).toContain("--store=shared");}
});

test("a check with one compiler books less, on both sides alike; every other call keeps the declared memory",()=>{
 const table=remoteOperationTableV1(),declared=schema.registration.spec.memoryMegabytes,less=1536;
 for(const [extra,megabytes] of [[{action:"check",parallelism:"1"},less],[{action:"check",parallelism:"2"},declared],[{action:"check"},declared],[{action:"build",parallelism:"1"},declared],[{action:"test",parallelism:"1"},declared]] as const){
  const values={configuration:"prototype",packages:"semio-a",lib:true,workspace:["."],...extra},resolved=resolveRemoteOperationV1(table,"cargo carried",values),asked=remoteRequestMemoryMegabytesV1("/none",table.get("cargo carried")!,values);
  expect(asked,JSON.stringify(extra)).toBe(megabytes);
  expect(resolved.ok).toBe(true);
  if(resolved.ok){
   expect(remoteBudgetV1(resolved.row,{seconds:60,memoryMegabytes:asked}).memoryMegabytes,JSON.stringify(extra)).toBe(megabytes);
   expect(remoteBudgetV1(resolved.row,{seconds:60,memoryMegabytes:1}).memoryMegabytes).toBe(megabytes);
   expect(remoteBudgetV1(resolved.row,{seconds:60,memoryMegabytes:3000}).memoryMegabytes).toBe(3000);
  }
 }
 const parsed=remoteRunArgumentsV1(["run","--on=any","cargo","carried","--source=/copy","--action=check","--configuration=prototype","--parallelism=1","--packages=semio-a","--lib","🌎️hub"]) as {target:{headroomMegabytes:number}};
 expect(parsed.target.headroomMegabytes).toBe(less);
 expect(table.get("cargo carried")!.spec.memoryMegabytes).toBe(declared);
});

test("one changed path moves only the packs around it",()=>{
 const limits=vectors.packs[0]!,names=(list:readonly CarriedRowV1[])=>{let at=0;return new Set(carriedPacksV1(list,limits).map(pack=>sha(carriedRowsTextV1(list.slice(at,at+=pack.files)))));};
 const before=names(rows),after=names(sortCarriedRowsV1([...rows,{path:"✏️s/3/new.rs",sha256:sha("n"),bytes:10,executable:false}]));
 expect([...after].filter(name=>!before.has(name)).length).toBeLessThanOrEqual(2);
});

test("the manifest reads back and refuses foreign paths, repeated or nested files, wrong sums and foreign bytes",()=>{
 const row=(path:string,bytes=1)=>({path,sha256:sha(path),bytes,executable:false}),pack=(files:number,content:number)=>[{sha256:sha("p"),bytes:1,files,content}];
 const text=carriedManifestTextV1([row("a"),row("b/c")],pack(2,2));
 expect(readCarriedManifestV1(text).rows).toEqual([row("a"),row("b/c")]);
 for(const list of [[row("../a")],[row("/a")],[row("a\\b")],[row(".git/config")],[row("a"),row("a")],[row("a"),row("a/b")],[row("b"),row("a")]])expect(()=>readCarriedManifestV1(carriedManifestTextV1(list,pack(list.length,list.length)))).toThrow();
 expect(()=>readCarriedManifestV1(carriedManifestTextV1([row("a")],pack(2,1)))).toThrow();
 expect(()=>readCarriedManifestV1(carriedManifestTextV1([row("a")],pack(1,7)))).toThrow();
 expect(()=>readCarriedManifestV1(text+"g\tx\n")).toThrow();
});

test("a folder arrives byte for byte, a second send uploads nothing and an edit only its pack and the manifest",()=>sandbox(async({source,held,send,receive})=>{
 put(source,{...FILES,".git/HEAD":"x","node_modules/a/index.js":"x"});chmodSync(join(source,"✏️s/🦀️.rs"),0o755);
 const request=await send();
 expect(remoteOperationProblemV1("CarriedSourceRequest"as never,request)).toBeUndefined();
 expect(request.files).toBe(4);
 const first=await receive(request);
 expect(tree(first.directory)).toEqual(FILES);
 if(process.platform!=="win32")expect([statSync(join(first.directory,"✏️s/🦀️.rs")).mode&0o111,statSync(join(first.directory,"Cargo.toml")).mode&0o111]).toEqual([0o111,0]);
 first.release();
 held.writes.length=0;expect(await send()).toEqual(request);expect(held.writes).toEqual([]);
 put(source,{"Cargo.toml":"[workspace]\nmembers=[]\n"});await send();expect(held.writes.length).toBe(2);
}));

test("the lane is brought to the manifest whatever it held: edited, stray, retyped and removed entries",()=>sandbox(async({root,source,held,send,receive})=>{
 put(source,FILES);const first=await receive(await send()),directory=first.directory;first.release();
 const kept=statSync(join(directory,"empty")).ino;
 writeFileSync(join(directory,"Cargo.toml"),"[workspacE]\n");put(directory,{"generated/x.rs":"x"});rmSync(join(directory,"✏️s/deep"),{recursive:true});writeFileSync(join(directory,"✏️s/deep"),"file");
 if(process.platform!=="win32"){mkdirSync(join(root,"outside"));put(root,{"outside/keep":"k"});symlinkSync(join(root,"outside"),join(directory,"link"));}
 const again=await receive(await send());
 expect(tree(directory)).toEqual(FILES);expect(existsSync(join(directory,"generated"))).toBe(false);expect(statSync(join(directory,"empty")).ino).toBe(kept);
 if(process.platform!=="win32")expect(readFileSync(join(root,"outside/keep"),"utf8")).toBe("k");
 again.release();
 rmSync(join(source,"✏️s"),{recursive:true});put(source,{"✏️s":"now a file"});
 const last=await receive(await send());expect(tree(directory)).toEqual({"Cargo.toml":FILES["Cargo.toml"],"empty":"","✏️s":"now a file"});last.release();
}));

test("equal files come from the checkout of the worker, a different file of the same size does not",()=>sandbox(async({source,checkout,held,send,receive})=>{
 put(source,FILES);put(checkout,FILES);const request=await send(),first=await receive(request);
 expect(held.reads).toEqual([request.manifest]);first.release();
 put(source,{"Cargo.toml":"[workspacX]\n"});held.reads.length=0;
 const second=await receive(await send());expect(readFileSync(join(second.directory,"Cargo.toml"),"utf8")).toBe("[workspacX]\n");expect(held.reads.length).toBe(2);second.release();
}));

test("damaged and missing blobs, a busy lane and links are refused",()=>sandbox(async({source,held,send,receive})=>{
 put(source,FILES);const request=await send(),pack=[...held.blobs.keys()].find(hash=>hash!==request.manifest)!,good=held.blobs.get(pack)!;
 held.blobs.set(pack,zstdCompressSync(Buffer.from("other")));await expect(receive(request)).rejects.toThrow(pack);
 held.blobs.delete(pack);await expect(receive(request)).rejects.toThrow(pack);
 held.blobs.set(pack,good);const open=await receive(request);
 await expect(receive(request)).rejects.toThrow("in use");open.release();(await receive(request)).release();
 if(process.platform!=="win32"){symlinkSync("Cargo.toml",join(source,"link"));await expect(send()).rejects.toThrow("link");}
}));

test("a sent source is named again by its manifest after the folder changed, and refused once a blob is gone or for an unknown digest",()=>sandbox(async({source,ledger,held,send,receive})=>{
 put(source,FILES);const request=await send(),renew=(manifest:string)=>renewCarriedSourceV1({manifest,ledger,content:held.content,instance:"i",signal});
 put(source,{"Cargo.toml":"changed"});held.writes.length=0;
 expect(await renew(request.manifest)).toEqual(request);expect(held.writes).toEqual([]);
 const lane=await receive(await renew(request.manifest));expect(tree(lane.directory)).toEqual(FILES);lane.release();
 await expect(renew("f".repeat(64))).rejects.toThrow("f".repeat(64));
 const gone=[...held.blobs.keys()].find(hash=>hash!==request.manifest)!;
 held.blobs.delete(gone);await expect(renew(request.manifest)).rejects.toThrow("content store");
 put(source,FILES);held.writes.length=0;expect(await renew(request.manifest)).toEqual(request);expect(held.writes).toEqual([gone]);
 held.blobs.delete(gone);const letGo=keepCarriedSourceV1({manifest:request.manifest,ledger,content:held.content,instance:"i",signal,milliseconds:5});
 for(let round=0;round<200&&!held.blobs.has(gone);round++)await Bun.sleep(5);letGo();expect(held.blobs.has(gone)).toBe(true);
}));

test("an equal folder elsewhere sends nothing",()=>sandbox(async({root,source,ledger,held,send})=>{
 put(source,FILES);put(join(root,"twin"),FILES);const request=await send();held.writes.length=0;
 expect(await sendCarriedSourceV1({source:join(root,"twin"),ledger,content:held.content,instance:"i",signal})).toEqual(request);expect(held.writes).toEqual([]);
}));

test("a cancelled send and receive stop",()=>sandbox(async({source,ledger,checkout,lane,held,send})=>{
 put(source,FILES);const request=await send(),stop=AbortSignal.abort();
 await expect(sendCarriedSourceV1({source,ledger,content:held.content,instance:"i",signal:stop})).rejects.toThrow();
 await expect(receiveCarriedSourceV1({request,checkout,lane,content:held.content,instance:"i",signal:stop})).rejects.toThrow();
}));

test("the operation is registered beside the catalogue, reads its command line and keeps folder and output here",()=>{
 const table=remoteOperationTableV1();
 expect(table.get("cargo carried")?.spec.capability).toBe("cargo");
 expect(remote.definitions.CarriedSourceRequest).toEqual({...schema.definitions.Request,properties:{...schema.definitions.Request.properties,manifest:schema.definitions.Sha256}}as never);
 expect(Object.keys(schema.messages.de).sort()).toEqual(Object.keys(schema.messages.en).sort());
 const parsed=remoteRunArgumentsV1(["run","--on=any","cargo","carried","--source=/copy","--action=build","--configuration=prototype","--target=wasm32-wasip2","--packages=semio-a","--lib","--output=/out","🌎️hub"]);
 expect(parsed).toMatchObject({id:"cargo carried",source:"/copy",arguments:{action:"build",packages:"semio-a",lib:true,output:"/out",workspace:["🌎️hub"]}});
 expect(()=>remoteRunArgumentsV1(["run","--on=any","cargo","carried","--action=check","--configuration=prototype","--packages=a","."])).toThrow("--source");
 expect(()=>remoteRunArgumentsV1(["run","--on=any","cargo","check","--source=/copy","ws"])).toThrow();
 for(const parallelism of ["0","-1","2 --x","100"])expect(resolveRemoteOperationV1(table,"cargo carried",{action:"check",configuration:"prototype",packages:"a",parallelism,workspace:["."]}).ok).toBe(false);
 for(const workspace of ["../x","/x"])expect(resolveRemoteOperationV1(table,"cargo carried",{action:"check",configuration:"prototype",packages:"a",workspace:[workspace]}).ok).toBe(false);
});

const cut={"g1-m01":{segment:2,bytes:50}};
const worker=(extra:object)=>createRemoteOperationsV1({root:"/checkout",replica:{origin:"g1-m04",cut:async()=>cut,ready:async()=>({ready:true,detail:"ready"}),namedSetup:async()=>({ready:true,detail:"ready"}),digest:()=>undefined},repo:"/bin/repo",environment:{PATH:"/bin"},capabilities:["cargo"],available:async()=>20000,waitMilliseconds:0,pollMilliseconds:1,sleep:async()=>{},directory:"/nonexistent-remote-operations",...extra});
const ask=(request:object,arguments_:object)=>({version:1,kind:"operation",nonce:"3".repeat(32),operation:{id:"cargo carried",arguments:arguments_},target:{kind:"worker",name:"g1-m04"},cut:{},language:"en",budget:{seconds:600,memoryMegabytes:2048},carriedSource:request})as never;

test("a worker runs the command in the lane from its own checkout, returns files and log by digest and frees the lane",()=>sandbox(async({source,checkout,lane,held,send,receive})=>{
 put(source,{...FILES,"hub/Cargo.toml":"[workspace]\n"});const request=await send(),arguments_={action:"build",configuration:"prototype",target:"wasm32-wasip2",packages:"semio-a",workspace:["hub"]};
 const operations=worker({artifacts:async()=>({content:held.content,instance:"i"}),carried:{lane,checkout}}),run=await operations.begin(ask(request,arguments_),signal);
 if(run.kind!=="run")throw Error(JSON.stringify(run));
 expect(run.cwd).toBe("/checkout");expect(run.argv).toEqual(["/bin/repo",...carriedCargoArgumentsV1(arguments_,join(lane,"t"))]);expect(run.env.SEMIO_OFFLOAD).toBe("never");
 const grant={SEMIO_HOST_CAPACITY_GRANT:"g",SEMIO_HOST_CAPACITY_PLAN:"p"};
 expect(checkoutRunEnvironmentV1(run,grant)).toEqual({...run.env,...grant});expect(checkoutRunEnvironmentV1(run,undefined)).toEqual(run.env);expect(checkoutRunEnvironmentV1({env:run.env},grant)).toEqual(run.env);
 expect(Object.keys(checkoutRunEnvironmentV1({env:{},prepareSnapshot:true},grant)).some(name=>name in grant)).toBe(false);
 const file=join(checkout,"semio_a.wasm");writeFileSync(file,"\0asm");
 const report=JSON.stringify({reason:"compiler-artifact",package_id:"path+file:///r/a#semio-a@0.1.0",filenames:[file]});
 const answer=JSON.parse(new TextDecoder().decode((await run.finish({exitCode:0,stdout:Buffer.from(report),stderr:Buffer.from("Finished")})).stdout));run.dispose();
 expect(remoteOperationProblemV1("Result",answer)).toBeUndefined();
 expect(answer.artifacts.map((row:{path:string})=>row.path)).toEqual(["cargo.log","wasm32-wasip2/prototype/semio_a.wasm"]);
 expect(new TextDecoder().decode(held.blobs.get(answer.artifacts[0].sha256))).toContain("Finished");
 (await receive(request)).release();
 const failing=await operations.begin(ask(request,arguments_),signal);if(failing.kind!=="run")throw Error("run");
 const failed=JSON.parse(new TextDecoder().decode((await failing.finish({exitCode:101,stdout:Buffer.alloc(0),stderr:Buffer.from("error[E0432]: x\n")})).stdout));failing.dispose();
 expect(failed).toMatchObject({status:"failed",fault:{code:"failed"},artifacts:[{path:"cargo.log"}]});
 const checking=await operations.begin(ask(request,{action:"check",configuration:"prototype",packages:"semio-a",workspace:["hub"]}),signal);if(checking.kind!=="run")throw Error("run");
 expect(JSON.parse(new TextDecoder().decode((await checking.finish({exitCode:0,stdout:Buffer.alloc(0),stderr:Buffer.alloc(0)})).stdout))).toMatchObject({status:"done",artifacts:[{path:"cargo.log"}]});checking.dispose();
}));

test("a worker refuses the operation without a source, a source on another operation, withheld Cargo and a busy lane",()=>sandbox(async({source,checkout,lane,held,send,receive})=>{
 put(source,FILES);const request=await send(),arguments_={action:"check",configuration:"prototype",packages:"a",workspace:["."]},seams={artifacts:async()=>({content:held.content,instance:"i"}),carried:{lane,checkout}};
 expect(await worker(seams).begin(ask(undefined as never,arguments_),signal)).toMatchObject({kind:"fail"});
 expect(await worker(seams).begin({...(ask(request,{})as object),operation:{id:"doctor",arguments:{}}}as never,signal)).toMatchObject({kind:"fail"});
 expect(await worker({...seams,withheld:()=>["cargo"]}).begin(ask(request,arguments_),signal)).toMatchObject({kind:"refuse"});
 const open=await receive(request);expect(await worker(seams).begin(ask(request,arguments_),signal)).toMatchObject({kind:"refuse",reason:"not-ready"});open.release();
}));

test("excluded symlink targets use lexical containment and match the Python oracle",()=>{
 const oracle=spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dir,"🔗️symlinks.py")],{encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 const actual=links.map(row=>carriedExcludedLinkV1(join(tmpdir(),"carried-source-root"),row.link,row.target));
 expect(actual).toEqual(links.map(row=>row.skip));expect(actual).toEqual(JSON.parse(oracle.stdout));
});

test("only declared advisory aliases and links into excluded source paths are skipped",()=>sandbox(async({root,source,send,receive})=>{
 if(process.platform==="win32")return;
 const canonical={"Cargo.toml":"ok","AGENTS.md":"canonical advice"};
 const playwright = ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright";
 put(source,{...canonical,".cache/build/out":"excluded",".venv/bin/placeholder":"excluded",[`${playwright}/chromium`]:"excluded"});mkdirSync(join(source,"pkg"));
 symlinkSync(join(root,"local-python"),join(source,".venv/bin/python"));
 symlinkSync("chromium",join(source,playwright,"current"));
 symlinkSync("AGENTS.md",join(source,"CLAUDE.md"));
 symlinkSync("../.cache/build",join(source,"pkg/dist"));
 const lane=await receive(await send());expect(tree(lane.directory)).toEqual(canonical);lane.release();
 rmSync(join(source,"pkg/dist"));symlinkSync(join(source,".cache/build"),join(source,"pkg/dist"));
 const absolute=await receive(await send());expect(tree(absolute.directory)).toEqual(canonical);absolute.release();
 rmSync(join(source,"pkg/dist"));symlinkSync(join(root,".cache"),join(source,"pkg/dist"));
 await expect(send()).rejects.toThrow("pkg/dist");
 rmSync(join(source,"pkg/dist"));symlinkSync("../Cargo.toml",join(source,"pkg/dist"));
 await expect(send()).rejects.toThrow("pkg/dist");
}));
