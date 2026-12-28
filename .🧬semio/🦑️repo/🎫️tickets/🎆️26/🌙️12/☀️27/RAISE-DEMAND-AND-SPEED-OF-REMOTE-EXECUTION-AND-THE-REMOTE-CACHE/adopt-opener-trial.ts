/** 🔓️ Opens a scratch partition shaped like the hub's `.cache/b/r` (folders, a hard link, a symbolic link, some thousand small files in `m`) with the function TypeScript builds and Nx use, `openRepositoryCachePartitionV1(root,"rust",control,mode)`, in the states on the way to being recognised, and reports after every opening what became of `m` and its content. One process per step, so the second opening is a fresh one.
 *
 * Runs only against a COPY of the code: `<work>/code` mirrors the opener's imports (its `rust` capacity shrunk, so that no large disk image can arise), `<work>/worlds/<state>` is the scratch checkout; HOME and TMPDIR lie below `<work>`, and the caller confines every write to `<work>` with `sandbox-exec`. The lease partition is opened in the directory form the hub has; the boot sweep runs with an empty image roster, so no disk image of the host is touched.
 *
 * Setting `<work>` up: `code` = the live files reached by the imports below (and by their dynamic imports, added as the run names them) plus `📋️project.json` and `package.json`, with `node_modules` linked; in its cache policy `partitions.rust` has capacityBytes 134217728, maximumLogicalBytes 133169152 and no hostSharePercent, minimumBytes or imageShards. Each step runs as `env -i` with PATH, HOME=<work>/home, TMPDIR=<work>/tmp, BUN_RUNTIME_TRANSPILER_CACHE_PATH=0, SEMIO_PRIVATE_REPOSITORY_PARENT=<work>/worlds, SEMIO_REPO_SELF_REINSTALL=off, under `sandbox-exec` with `(deny file-write*)` but `(subpath <work>)` and `/dev/null`, and `(deny network*)` but unix sockets.
 * A state whose name ends in `-quiet` has content that was last written a day ago, the others were written just now.
 * Usage: bun adopt-opener-trial.ts <work> <arrange|open> <state> [existing|create] */
import {existsSync,linkSync,lstatSync,lutimesSync,mkdirSync,readdirSync,readFileSync,readlinkSync,realpathSync,renameSync,symlinkSync,utimesSync,writeFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {spawnSync} from "node:child_process";
import {join,relative} from "node:path";

const [work,step,state,mode="existing"]=process.argv.slice(2) as [string,string,string,"existing"|"create"];
if(!work?.startsWith("/private/tmp/claude-501/")||realpathSync(work)!==work)throw Error("canonical scratch work folder required");
for(const name of Object.keys(process.env))if(/^(SEMIO|REPO|NX)_/u.test(name)&&!["SEMIO_PRIVATE_REPOSITORY_PARENT","SEMIO_REPO_SELF_REINSTALL"].includes(name))throw Error("variable set: "+name);
if(!process.env.HOME?.startsWith(work))throw Error("HOME must lie below the work folder");

const code=join(work,"code"),framework=join(code,"🧰️framework"),processModule=join(framework,"🔨️modules/🏃️process"),storage=join(processModule,"📦️artifacts/🏗️native-build/💾️storage"),library=join(framework,"🛍️products/🦑️repo/🔨️modules/📚️library"),budgetModule=join(library,"⚡️caching/💾️storage/🔒️enforcement/📦️budget");
const root=join(work,"worlds",state),directory=join(root,".cache/b/r"),mount=join(directory,"m"),record=join(work,"worlds",state+".json");
const budget=(await import(join(budgetModule,"🟦️.ts"))).repositoryCacheBudgetV1,directoryLib=await import(join(storage,"📁️directory/🟦️.ts"));

/** 🧮️ Every entry below `top` with its kind and, for a file, its bytes and the group of names that share its inode. */
function manifest(top:string):string[]{
 const rows:string[]=[],links=new Map<string,string>();
 const walk=(at:string):void=>{for(const name of readdirSync(at).sort()){const path=join(at,name),row=lstatSync(path),local=relative(top,path);
  if(row.isSymbolicLink())rows.push(local+" -> "+readlinkSync(path));
  else if(row.isDirectory()){rows.push(local+"/");walk(path);}
  else{const key=row.dev+":"+row.ino;if(!links.has(key))links.set(key,local);rows.push(local+" "+createHash("sha256").update(readFileSync(path)).digest("hex").slice(0,12)+(row.nlink>1?" linked with "+links.get(key):""));}}};
 walk(top);return rows;
}
/** 🔎️ Where each original entry is now: still below `m`, or elsewhere below `.cache/b`. */
function content(original:readonly string[]):string{
 const now=existsSync(mount)?new Set(manifest(mount)):new Set<string>(),missing=original.filter(row=>!now.has(row)),extra=[...now].filter(row=>!original.includes(row));
 const elsewhere:string[]=[];for(const sibling of readdirSync(join(root,".cache/b")))for(const top of [join(root,".cache/b",sibling,"m"),join(root,".cache/b",sibling)]){if(top!==mount&&sibling!=="c"&&sibling!=="l"&&existsSync(join(top,"tree"))){elsewhere.push(relative(root,top)+(manifest(top).filter(row=>original.includes(row)).length===original.length?" (complete)":" (partial)"));break;}}
 return `${original.length-missing.length}/${original.length} in m`+(extra.length?`, new in m: ${extra.slice(0,3).join(", ")}`:"")+(elsewhere.length?`, found in ${elsewhere.join(", ")}`:missing.length?", the rest NOWHERE below .cache/b":"");
}
const images=():string[]=>spawnSync("/usr/bin/hdiutil",["info"],{encoding:"utf8"}).stdout.split("\n").filter(line=>line.includes(work)).map(line=>line.replaceAll(work,"<work>").replace(/\s+/gu," ").trim());
const look=()=>({inode:lstatSync(mount,{throwIfNoEntry:false})?.ino??null,partition:existsSync(directory)?readdirSync(directory).sort():null,beside:readdirSync(join(root,".cache/b")).sort(),images:images()});

if(step==="arrange"){
 const limits={filesystemBytes:budget(code).partitions.rust.filesystemBytes,maximumPhysicalBytes:budget(code).partitions.rust.capacityBytes};
 mkdirSync(join(mount,"tree"),{recursive:true});
 for(let folder=0;folder<30;folder++){mkdirSync(join(mount,"tree","d"+folder,"deep"),{recursive:true});for(let file=0;file<100;file++)writeFileSync(join(mount,"tree","d"+folder,file%2?"deep":"",`f${file}`),`content ${folder} ${file}\n`);}
 linkSync(join(mount,"tree/d0/f0"),join(mount,"tree/hard"));symlinkSync("d0/f0",join(mount,"tree/soft"));
 const stamp=(path:string)=>{const row=lstatSync(path,{bigint:true});return{dev:String(row.dev),ino:String(row.ino),mode:Number(row.mode)};},put=(name:string,bytes:string|Buffer)=>{writeFileSync(join(directory,name+".new"),bytes,{mode:0o600,flag:"wx"});renameSync(join(directory,name+".new"),join(directory,name));};
 const anchor=(bytes?:string)=>put("fixed.dir",bytes??directoryLib.nativeDirectoryAnchorBytesV1({version:1,kind:"directory-partition",...limits,underlying:stamp(join(directory,"v")),caseFold:"insensitive"}));
 const receipt=()=>{const row=lstatSync(join(directory,"fixed.dir"));put("image.json",JSON.stringify({version:1,mountDirectory:stamp(join(directory,"v")),platform:process.platform,dev:row.dev,ino:row.ino,size:row.size,...limits})+"\n");};
 mkdirSync(join(directory,"v"));anchor();
 if(state.startsWith("1-"))receipt();
 if(state.startsWith("3-")){receipt();renameSync(join(directory,"fixed.dir"),join(work,"worlds",state+".anchor-kept"));}
 if(state.startsWith("4-")){receipt();writeFileSync(join(directory,"fixed.dir"),"");}
 if(state.startsWith("5-"))put("image.json","{");
 const old=new Date(Date.now()-86_400_000);for(const name of readdirSync(directory))utimesSync(join(directory,name),old,old);
 if(state.endsWith("-quiet")){const age=(at:string):void=>{for(const name of readdirSync(at)){const path=join(at,name);if(lstatSync(path).isDirectory())age(path);lutimesSync(path,old,old);}};age(mount);}
 writeFileSync(record,JSON.stringify({original:manifest(mount),...look()}));
 console.log("ARRANGED",JSON.stringify({entries:readdirSync(directory).sort(),files:manifest(mount).length}));
}else{
 const before=look(),{original,inode}=JSON.parse(readFileSync(record,"utf8")) as {original:string[];inode:number};
 const {privateRepositoryInvocationV1}=await import(join(library,"🧪️testing/🧫️private-repository/📥️invocation/🟦️.ts")),routing=await import(join(processModule,"📦️packages/🟦️typescript/🧭️routing/🟦️.ts"));
 const opening=await import(join(budgetModule,"📥️opening/♻️reset/🟦️.ts")),shared=await import(join(budgetModule,"📥️opening/🟦️.ts")),budgetLib=await import(join(budgetModule,"🟦️.ts")),heal=await import(join(storage,"🌐️platform/🥾️boot/🩹️recovery/🩺️heal/🟦️.ts")),backends=await import(join(storage,"🔌️backends/📋️contract/🟦️.ts")),errors=await import(join(processModule,"🏗️build/🗣️language/🚨️error/🟦️.ts"));
 const said=(error:unknown):string=>{const row=error as Error&{key?:string;code?:string;errors?:unknown[]};return (errors.isRepoErrorV1(row)?row.key+": "+errors.renderRepoErrorV1(row,"en"):row.name+": "+row.message).replaceAll(work,"<work>")+(row.errors?" ["+row.errors.map(said).join(" | ")+"]":"");};
 let answer="no answer";const started=Date.now(),note=(text:string)=>{answer=(answer==="no answer"?"":answer+" | ")+text+" after "+((Date.now()-started)/1000).toFixed(1)+" s";};
 const late=new Set<string>();for(const event of ["uncaughtException","unhandledRejection"])process.on(event,error=>late.add(said(error)));
 process.chdir(root);
 await Promise.race([Bun.sleep(40_000).then(()=>{note("NOT SETTLED");}),privateRepositoryInvocationV1(root)(async(original_:unknown)=>{
  const control=routing.createIssuedResourceControlV1(original_,"cache:adopt-opener-trial",0);
  for(const lease of [budgetLib.repositoryCacheControlDirectoryV1(root),shared.repositoryLeaseDirectoryV1(root)])await heal.healNativeProcessBootV1({leaseDirectory:lease,control,roster:async()=>[]});
  await backends.withNativeStorageSelectionAtV1([budgetLib.repositoryCacheBudgetV1(root).partitions.leases.directory],{platform:process.platform,backend:"directory-partition"},async()=>{
   try{
    const image=await opening.openRepositoryCachePartitionV1(root,"rust",control,mode);
    const name="written-"+Date.now();writeFileSync(join(image.root,name),"written through the opened partition\n");
    note(`OPENED at ${relative(root,image.root)} backed by ${relative(root,image.image)}, one file written`);
    await image.close();note("closed");
   }catch(error){note("REFUSED "+said(error));}
  });
 },{maximumElapsedMilliseconds:40_000}).then(()=>note("invocation settled"),(error:unknown)=>{note("invocation: "+said(error));})]);
 const after=look(),written=existsSync(mount)?readdirSync(mount).filter(name=>name.startsWith("written-")):[];
 console.log("RESULT",JSON.stringify({mode,answer:answer.slice(0,900),late:[...late].map(line=>line.slice(0,300)).slice(0,3),sameFolder:after.inode===inode,content:content([...original,...written.map(name=>name+" "+createHash("sha256").update("written through the opened partition\n").digest("hex").slice(0,12))]),written:written.length,partition:after.partition,beside:after.beside,images:{before:before.images,after:after.images}}));
 process.exit(0);
}
