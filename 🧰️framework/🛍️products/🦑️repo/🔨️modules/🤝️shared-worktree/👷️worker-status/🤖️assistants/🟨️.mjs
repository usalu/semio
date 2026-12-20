import {execFile} from "node:child_process";
import {createHash} from "node:crypto";
import {constants,existsSync} from "node:fs";
import {access,chmod,copyFile,mkdir,mkdtemp,open,rename,rm,symlink,writeFile} from "node:fs/promises";
import {homedir} from "node:os";
import {dirname,join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {accountsCatalogV1,detectToolV1,redactAccountsV1} from "../🟨️accounts.mjs";
import pins from "./🔣️.json" with {type:"json"};

/** 📌️ The pinned per-user downloads of the eight tools (`🔣️.json`, schema `🧬️schema/🔣️.json`). */
export const assistantPinsV1=pins;

/** 🖥️ The pin host of a machine: `<platform>-<arch>` as Node names them. */
export const assistantHostV1=(platform=process.platform,arch=process.arch)=>`${platform}-${arch}`;

/** 📦️ What a host gets for one tool: the download, the manual step, or `undefined` when the tool does not exist for that host. */
export function assistantDistributionV1(id,host=assistantHostV1()){
 if(!accountsCatalogV1.some(row=>row.id===id))throw Error(`Unknown tool ${id}`);
 return pins.tools[id].hosts[host];
}

/** 💬️ One bilingual line of the installer. */
export function assistantNoticeV1(key,values={}){
 const fill=text=>text.replace(/\{(\w+)\}/gu,(_,name)=>String(values[name]??""));
 const texts={
  present:["{tool} is installed ({version}); nothing to do","{tool} ist installiert ({version}); nichts zu tun"],
  absent:["{tool} is not installed","{tool} ist nicht installiert"],
  none:["{tool} does not exist for {host}; nothing to install","{tool} gibt es für {host} nicht; nichts zu installieren"],
  manual:["{tool} cannot be installed unattended on {host}: {step}","{tool} kann auf {host} nicht unbeaufsichtigt installiert werden: {step}"],
  download:["{tool} {version}: downloading {megabytes} MB","{tool} {version}: {megabytes} MB werden heruntergeladen"],
  progress:["{tool}: {percent} % of {megabytes} MB","{tool}: {percent} % von {megabytes} MB"],
  installed:["{tool} {version} installed at {path}","{tool} {version} installiert unter {path}"],
  mismatch:["{tool}: the download does not match its pin ({reason})","{tool}: der Download entspricht nicht seinem Pin ({reason})"],
  failed:["{tool} is still missing after its install","{tool} fehlt nach seiner Installation noch"],
  usage:["usage: 🟨️.mjs prepare|verify <tool>","Aufruf: 🟨️.mjs prepare|verify <Werkzeug>"]
 }[key];
 return `[assistants] ${fill(texts[0])} / ${fill(texts[1])}`;
}

const run=(command,args,{signal,timeoutMs=1200000,cwd}={})=>new Promise((done,fail)=>execFile(command,args,{signal,timeout:timeoutMs,cwd,windowsHide:true,maxBuffer:16*1048576,encoding:"utf8"},(error,stdout,stderr)=>error===null?done(stdout):fail(Error(`${command} ${error.code??""}: ${redactAccountsV1(String(stderr).trim().slice(-400))}`))));

/** ⬇️ Streams `url` into `file`, hashing on the way; refuses a size or sha256 other than the pin and reports progress every tenth. */
export async function downloadPinnedV1({url,sha256,bytes},file,{signal,progress=()=>{},fetcher=fetch}={}){
 const response=await fetcher(url,{signal,redirect:"follow"});
 if(!response.ok||response.body===null)throw Error(`HTTP ${response.status}`);
 const hash=createHash("sha256"),handle=await open(file,"w");
 let seen=0,step=0;
 try{for await(const chunk of response.body){hash.update(chunk);seen+=chunk.length;await handle.write(chunk);const tenth=Math.floor(seen*10/bytes);if(tenth>step){step=tenth;progress(Math.min(100,tenth*10));}}}finally{await handle.close();}
 const digest=hash.digest("hex");
 if(seen!==bytes||digest!==sha256){await rm(file,{force:true});throw Error(`${seen} bytes, sha256 ${digest.slice(0,12)}…`);}
 return file;
}

const placesOf=environment=>{
 const windows=process.platform==="win32",home=windows?environment.USERPROFILE??homedir():environment.HOME??homedir();
 return {windows,home,bin:join(home,".local","bin"),share:windows?environment.LOCALAPPDATA??join(home,"AppData","Local"):join(home,".local","share"),work:windows?join(environment.LOCALAPPDATA??join(home,"AppData","Local"),"semio","assistants"):join(home,".cache","semio","assistants")};
};

const extract=async(archive,format,destination,strip,signal)=>{
 await mkdir(destination,{recursive:true});
 if(format==="zip"&&process.platform==="darwin")return run("ditto",["-x","-k",archive,destination],{signal});
 await run("tar",[format==="zip"?"-xf":"-xzf",archive,"-C",destination,...strip>0?[`--strip-components=${strip}`]:[]],{signal});
};

const move=(from,to)=>rename(from,to).catch(async error=>{
 if(error?.code!=="EXDEV")throw error;
 await run(process.platform==="darwin"?"ditto":"cp",process.platform==="darwin"?[from,to]:["-a",from,to]);
 await rm(from,{recursive:true,force:true});
});

const writable=async folder=>access(folder,constants.W_OK).then(()=>true,()=>false);

const onUserPath=async(places,signal)=>{
 if(!places.windows)return;
 const script=`$p=[Environment]::GetEnvironmentVariable('Path','User');$b='${places.bin.replaceAll("'","''")}';if(-not (($p -split ';') -contains $b)){[Environment]::SetEnvironmentVariable('Path',(@($p,$b)|Where-Object{$_}) -join ';','User')}`;
 await run("powershell",["-NoProfile","-NonInteractive","-Command",script],{signal,timeoutMs:60000});
};

const installers={
 app:async({install},archive,{work,signal,home})=>{
  const target=await writable("/Applications")?"/Applications":join(home,"Applications"),staging=join(work,"app");
  await rm(staging,{recursive:true,force:true});
  await extract(archive,"zip",staging,0,signal);
  const plist=join(staging,install.app,"Contents","Info.plist"),bundle=(await run("plutil",["-extract","CFBundleIdentifier","raw","-o","-",plist],{signal})).trim();
  if(bundle!==install.bundle)throw Error(`bundle ${bundle}`);
  await mkdir(target,{recursive:true});
  if(existsSync(join(target,install.app)))throw Error(`${join(target,install.app)} exists`);
  await move(join(staging,install.app),join(target,install.app));
  return join(target,install.app);
 },
 binary:async({install},archive,{work,signal,places})=>{
  const name=`${install.name}${places.windows?".exe":""}`,staging=join(work,"binary");
  let source=archive;
  if(install.format!=="binary"){await rm(staging,{recursive:true,force:true});await extract(archive,install.format,staging,0,signal);source=join(staging,...install.member.split("/"));}
  await mkdir(places.bin,{recursive:true});
  const path=join(places.bin,name);
  await copyFile(source,`${path}.partial`);await chmod(`${path}.partial`,0o755);await rename(`${path}.partial`,path);
  await onUserPath(places,signal);
  return path;
 },
 package:async({install},archive,{work,signal,places,version})=>{
  const home=places.windows?join(places.share,install.home,"versions",version):join(places.share,install.home,version),staging=join(work,"package");
  await rm(staging,{recursive:true,force:true});
  await extract(archive,install.format,staging,install.strip,signal);
  await mkdir(dirname(home),{recursive:true});
  await rm(home,{recursive:true,force:true});
  await move(staging,home);
  const entry=join(home,...install.entry.split("/"));
  await mkdir(places.bin,{recursive:true});
  if(places.windows){await writeFile(join(places.bin,`${install.name}.cmd`),`@echo off\r\n"${entry}" %*\r\n`);await onUserPath(places,signal);}
  else{await chmod(entry,0o755);const link=join(places.bin,install.name);await rm(link,{force:true});await symlink(entry,link);}
  return entry;
 },
 installer:async({install},archive,{signal})=>{
  const program=archive.endsWith(".exe")?archive:`${archive}.exe`;
  if(program!==archive)await rename(archive,program);
  await run(program,install.arguments,{signal});
  return program;
 },
 squirrel:async({install,bytes},archive,{work,signal})=>{
  const folder=join(work,"squirrel");
  await rm(folder,{recursive:true,force:true});
  await mkdir(folder,{recursive:true});
  await rename(archive,join(folder,install.package));
  await run("tar",["-xf",install.package,install.updater],{signal,cwd:folder});
  await writeFile(join(folder,"RELEASES"),`${install.sha1.toUpperCase()} ${install.package} ${bytes}`);
  await run(join(folder,...install.updater.split("/")),["--install",folder,"--silent"],{signal});
  return folder;
 },
 appimage:async({install},archive,{places})=>{
  const folder=join(places.home,"Applications"),path=join(folder,install.file);
  await mkdir(folder,{recursive:true});
  await move(archive,path);await chmod(path,0o755);
  return path;
 }
};

/** 🔎️ Verifies one tool: 0 when it is installed in any version, when it does not exist for this host or when the host can only install it by hand (the step is printed), 1 when the readiness loop has to install it. */
export async function verifyAssistantV1(id,{detect=detectToolV1,host=assistantHostV1(),say=line=>console.log(line),distribution=assistantDistributionV1(id,host)}={}){
 const found=await detect({id});
 if(found.installed){say(assistantNoticeV1("present",{tool:id,version:found.version??"?"}));return 0;}
 if(!found.supported||distribution===undefined){say(assistantNoticeV1("none",{tool:id,host}));return 0;}
 if(distribution.manual!==undefined){say(assistantNoticeV1("manual",{tool:id,host,step:`${distribution.manual.en} / ${distribution.manual.de}`}));return 0;}
 say(assistantNoticeV1("absent",{tool:id}));
 return 1;
}

/** 📥️ Installs one missing tool from its pin per user: download with progress, size and sha256 check, the install of its kind, then the same detection as the record must find it; a tool already present, absent for the host or manual is left alone. `signal` cancels download and installer; the work folder is removed in every case. */
export async function prepareAssistantV1(id,{signal,detect=detectToolV1,host=assistantHostV1(),environment=process.env,say=line=>console.log(line),fetcher=fetch,distribution=assistantDistributionV1(id,host),version=pins.tools[id].version}={}){
 if(await verifyAssistantV1(id,{detect,host,say,distribution})===0)return null;
 const places=placesOf(environment),megabytes=Math.max(1,Math.round(distribution.bytes/1048576));
 await mkdir(places.work,{recursive:true});
 const work=await mkdtemp(join(places.work,`${id}-`));
 try{
  say(assistantNoticeV1("download",{tool:id,version,megabytes}));
  const archive=join(work,decodeURIComponent(new URL(distribution.url).pathname.split("/").pop()));
  await downloadPinnedV1(distribution,archive,{signal,fetcher,progress:percent=>say(assistantNoticeV1("progress",{tool:id,percent,megabytes}))}).catch(error=>{throw Error(assistantNoticeV1("mismatch",{tool:id,reason:redactAccountsV1(error?.message??error)}));});
  const path=await installers[distribution.install.kind](distribution,archive,{work,signal,places,home:places.home,version});
  const found=await detect({id});
  if(!found.installed)throw Error(assistantNoticeV1("failed",{tool:id}));
  say(assistantNoticeV1("installed",{tool:id,version:found.version??version,path}));
  return path;
 }finally{await rm(work,{recursive:true,force:true}).catch(()=>{});}
}

if(process.argv[1]&&pathToFileURL(resolve(process.argv[1])).href===import.meta.url){
 const [command,id]=process.argv.slice(2),stop=new AbortController();
 for(const name of ["SIGINT","SIGTERM"])process.once(name,()=>stop.abort());
 if(!["prepare","verify"].includes(command)||!accountsCatalogV1.some(row=>row.id===id)){console.error(assistantNoticeV1("usage"));process.exitCode=2;}
 else try{process.exitCode=command==="verify"?await verifyAssistantV1(id):(await prepareAssistantV1(id,{signal:stop.signal}),0);}catch(error){console.error(redactAccountsV1(error?.message??error));process.exitCode=1;}
}
