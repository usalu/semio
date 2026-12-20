import {execFile} from "node:child_process";
import {createHmac,randomBytes,randomUUID} from "node:crypto";
import {existsSync,readdirSync} from "node:fs";
import {mkdir,readFile,readdir,rename,rm,writeFile} from "node:fs/promises";
import {homedir} from "node:os";
import {dirname,join,posix,resolve,win32} from "node:path";
import {pathToFileURL} from "node:url";
import schema from "./🧬️accounts.json" with {type:"json"};

const ORIGIN=/^[a-z0-9][a-z0-9-]{0,39}$/u,VERSION=/^[0-9A-Za-z][0-9A-Za-z._+-]{0,39}$/u,PLAN=/^[a-z0-9][a-z0-9._-]{0,39}$/u,EMAIL=/[^\s@"'<>()[\]{},;:]+@[^\s@"'<>()[\]{},;:]+/gu;

/** 📇️ The eight tools in record order, their kind, provider, platforms and where to sign in (`🧬️accounts.json#/$defs/catalog`). */
export const accountsCatalogV1=Object.freeze(schema.$defs.catalog.const.map(row=>Object.freeze(row)));

/** ⏱️ Republish period, staleness, the bound of one external read and the salt file (`🧬️accounts.json#/$defs/policy`). */
export const accountsPolicyV1=Object.freeze(schema.$defs.policy.const);

/** 🫥️ Replaces every email-like part of a text, so no notice, log line or error ever carries an address. */
export const redactAccountsV1=text=>String(text??"").replace(EMAIL,"‹redacted›");

/** 📂️ Where the accounts record of an origin lives: `<store>/v1/origins/<origin>/accounts.json`. */
export const accountsPathV1=(storeRoot,origin)=>join(storeRoot,"v1","origins",origin,"accounts.json");

/** 🏃️ Runs one command and answers its trimmed standard output (also of a non-zero exit that printed one, as `claude auth status` does when signed out), `null` when it is missing, printed nothing on failure or exceeds `timeoutMs`; `environment` replaces the inherited one. */
export const runAccountsCommandV1=(command,args,timeoutMs=accountsPolicyV1.commandMs,environment=process.env)=>new Promise(done=>{
 try{execFile(command,args,{timeout:timeoutMs,windowsHide:true,maxBuffer:4*1048576,encoding:"utf8",env:environment},(error,stdout)=>{const out=String(stdout??"").trim();done(error===null||typeof error.code==="number"&&error.killed!==true&&out.length>0?out:null);});}catch{done(null);}
});

/** 🗄️ The named read-only queries the readers ask a local SQLite file (opened `immutable`, never written). */
export const ACCOUNTS_QUERIES_V1=Object.freeze({
 "chromium-session":"select count(*) as n from cookies where host_key like ? and name = ? and (expires_utc = 0 or expires_utc > ?)",
 "cursor-account":"select key, case when key = 'cursorAuth/accessToken' then cast(length(value) as text) else value end as v from ItemTable where key in ('cursorAuth/accessToken','cursorAuth/stripeMembershipType','cursorAuth/stripeMembershipAuthId','adminSettings.cachedAuthId')",
 "cursor-email":"select value as v from ItemTable where key = 'cursorAuth/cachedEmail'"
});

/** 🗄️ Answers the rows of one named query of a local SQLite file, `null` when it cannot be opened; `node:sqlite` in Node and Bun alike. */
export async function querySqliteV1(path,name,params=[]){
 try{
  const {DatabaseSync}=await import("node:sqlite"),db=new DatabaseSync(`file:${encodeURI(path.replaceAll("\\","/"))}?immutable=1`,{readOnly:true});
  try{return db.prepare(ACCOUNTS_QUERIES_V1[name]).all(...params).map(row=>({...row}));}finally{db.close();}
 }catch{return null;}
}

const read=async file=>{try{return await readFile(file,"utf8");}catch{return null;}};
const parse=text=>{try{return JSON.parse(text);}catch{return null;}};
const exists=path=>existsSync(path);
const list=directory=>{try{return readdirSync(directory);}catch{return [];}};
const versionOf=(text,pattern=/(\d+\.\d+\.\d+[0-9A-Za-z._+-]*)/u)=>{const found=String(text??"").match(pattern)?.[1];return found!==undefined&&VERSION.test(found)?found:null;};
const planOf=value=>{const plan=typeof value==="string"?value.trim().toLowerCase().replace(/\s+/gu,"-"):"";return PLAN.test(plan)?plan:null;};
const text=value=>typeof value==="string"&&value.trim().length>0?value.trim().replace(/^"(.*)"$/u,"$1"):null;
const claims=token=>{try{return JSON.parse(Buffer.from(String(token).split(".")[1],"base64url").toString("utf8"));}catch{return null;}};

/** 🔏️ The 12-digit fingerprint of an account: HMAC-SHA-256 of `<provider>:<id>` under the fleet salt, `null` without salt or id. */
export const accountFingerprintV1=(salt,provider,id)=>typeof salt==="string"&&salt.length>0&&typeof id==="string"&&id.length>0?createHmac("sha256",salt).update(`${provider}:${id}`).digest("hex").slice(0,12):null;

const quietEnvironment=environment=>Object.fromEntries(Object.entries(environment).filter(([key])=>!/^(CLAUDE|ANTHROPIC_|CODEX_SANDBOX|OPENAI_API_KEY)/u.test(key)));

const placesOf=(platform,environment)=>{
 const P=platform==="windows"?win32:posix,home=platform==="windows"?environment.USERPROFILE??homedir():environment.HOME??homedir();
 const data=platform==="macos"?P.join(home,"Library","Application Support"):platform==="windows"?environment.APPDATA??P.join(home,"AppData","Roaming"):environment.XDG_CONFIG_HOME??P.join(home,".config");
 const local=environment.LOCALAPPDATA??P.join(home,"AppData","Local");
 const path=String((platform==="windows"?environment.Path??environment.PATH:environment.PATH)??"").split(platform==="windows"?";":":").filter(Boolean);
 const bins=platform==="windows"?[P.join(home,".local","bin"),...path,P.join(data,"npm"),P.join(local,"agy","bin"),P.join(local,"cursor-agent")]:[...path,P.join(home,".local","bin"),"/opt/homebrew/bin","/usr/local/bin",P.join(home,".claude","local"),P.join(home,".npm-global","bin"),P.join(home,"bin")];
 return {P,home,data,local,bins};
};

const APPS={
 "claude-desktop":{bundle:"com.anthropic.claudefordesktop",mac:["Claude.app"],windows:[["AnthropicClaude","claude.exe"]],uninstall:["Claude*"],appx:["*Claude*","*Anthropic*"]},
 "codex-app":{bundle:"com.openai.codex",mac:["Codex.app","ChatGPT.app"],windows:[],uninstall:[],appx:["*Codex*","*OpenAI*"]},
 "antigravity-app":{bundle:"com.google.antigravity",mac:["Antigravity.app"],windows:[["Programs","Antigravity","Antigravity.exe"]],uninstall:["Antigravity*"],linux:{name:"Antigravity",directories:["/usr/share/antigravity","/opt/Antigravity"],package:["antigravity","Antigravity-x64/antigravity-app"]}},
 "cursor-app":{bundle:"com.todesktop.230313mzl4w4u92",mac:["Cursor.app","Grok Build.app"],windows:[["Programs","cursor","Cursor.exe"]],uninstall:["Cursor*","Grok Build*"],linux:{name:"Cursor",directories:["/usr/share/cursor","/opt/Cursor","/opt/cursor"],package:["cursor","Cursor"]}}
};
const CLIS={"claude-cli":["claude"],"codex-cli":["codex"],"antigravity-cli":["agy"],"cursor-cli":["cursor-agent"]};

const WINDOWS_APPS=apps=>`$u=@(Get-ItemProperty -Path 'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\*' -ErrorAction SilentlyContinue);$r=@{};foreach($e in (ConvertFrom-Json '${JSON.stringify(apps).replaceAll("'","''")}').PSObject.Properties){$v=$null;foreach($p in $e.Value.paths){if(Test-Path -LiteralPath $p){$v=(Get-Item -LiteralPath $p).VersionInfo.ProductVersion;break}};if($v -eq $null){foreach($n in $e.Value.uninstall){$k=$u|Where-Object{$_.DisplayName -like $n}|Select-Object -First 1;if($k){$v=[string]$k.DisplayVersion;break}}};if($v -eq $null -and $e.Value.appx){$k=Get-AppxPackage|Where-Object{$_.Name -like $e.Value.appx[0] -and $_.Publisher -like $e.Value.appx[1]}|Select-Object -First 1;if($k){$v=$k.Version.ToString()}};$r[$e.Name]=$v};$r|ConvertTo-Json -Compress`;

const macApp=async(id,{run,exists},places)=>{
 for(const name of APPS[id].mac)for(const folder of ["/Applications",places.P.join(places.home,"Applications")]){
  const plist=places.P.join(folder,name,"Contents","Info.plist");
  if(!exists(plist))continue;
  const key=field=>run("plutil",["-extract",field,"raw","-o","-",plist]);
  if(await key("CFBundleIdentifier")!==APPS[id].bundle)continue;
  return {installed:true,version:versionOf(await key("CFBundleShortVersionString"),/^(\S+)$/u)};
 }
 return {installed:false,version:null};
};

const linuxApp=async(id,{file,exists,list},places)=>{
 const {name,directories,package:[home,entry]}=APPS[id].linux,share=places.P.join(places.home,".local","share",home);
 for(const directory of directories){
  const manifest=places.P.join(directory,"resources","app","package.json");
  if(exists(manifest))return {installed:true,version:versionOf(parse(await file(manifest)??"null")?.version,/^(\S+)$/u)};
 }
 const installed=list(share).filter(version=>VERSION.test(version)&&exists(places.P.join(share,version,...entry.split("/")))).sort((left,right)=>right.localeCompare(left,"en",{numeric:true}))[0];
 if(installed!==undefined)return {installed:true,version:installed};
 const image=list(places.P.join(places.home,"Applications")).map(entry=>entry.match(new RegExp(`^${name}-(\\d[0-9A-Za-z._+]*?)(?:-x86_64|-x64)?\\.AppImage$`,"iu"))).find(Boolean);
 return image?{installed:true,version:versionOf(image[1],/^(\S+)$/u)}:{installed:false,version:null};
};

const cliOf=async(id,{exists,run},places,platform,environment)=>{
 const names=CLIS[id].flatMap(name=>platform==="windows"?[`${name}.exe`,`${name}.cmd`]:[name]);
 for(const directory of places.bins)for(const name of names){
  const path=places.P.join(directory,name);
  if(!exists(path))continue;
  const [command,args]=path.endsWith(".cmd")?[environment.ComSpec??"cmd.exe",["/d","/c",path,"--version"]]:[path,["--version"]];
  return {installed:true,path,version:versionOf(await run(command,args,accountsPolicyV1.commandMs,quietEnvironment(environment)),id==="cursor-cli"?/^(\S+)/u:undefined)};
 }
 return {installed:false,path:null,version:null};
};

const keychain=async(run,platform,service,account)=>platform==="macos"?await run("security",["find-generic-password","-s",service,...account===undefined?[]:["-a",account]])!==null:platform==="windows"?String(await run("cmdkey",[`/list:${service}${account===undefined?"*":`:${account}`}`])??"").toLowerCase().includes(service.toLowerCase()):null;

const accountReaders={
 "claude-desktop":async({sqlite,file,exists,nowMs},places)=>{
  const folder=places.P.join(places.data,"Claude"),cookies=[places.P.join(folder,"Network","Cookies"),places.P.join(folder,"Cookies")].find(exists);
  const rows=cookies===undefined?null:await sqlite(cookies,"chromium-session",["%claude.ai","sessionKey",((BigInt(nowMs)+11644473600000n)*1000n).toString()]);
  return {signedIn:rows===null?null:Number(rows[0]?.n??0)>0,plan:null,account:text(parse(await file(places.P.join(folder,"config.json"))??"null")?.lastKnownAccountUuid),email:null};
 },
 "claude-cli":async({run,file,environment,reveal},places,cli)=>{
  const status=parse(await run(cli.path,["auth","status"],accountsPolicyV1.commandMs,quietEnvironment(environment))??"null");
  if(status===null||typeof status.loggedIn!=="boolean")return {signedIn:null,plan:null,account:null,email:null};
  const config=parse(await file(environment.CLAUDE_CONFIG_DIR?places.P.join(environment.CLAUDE_CONFIG_DIR,".claude.json"):places.P.join(places.home,".claude.json"))??"null")?.oauthAccount;
  return {signedIn:status.loggedIn,plan:status.loggedIn?planOf(status.subscriptionType):null,account:status.loggedIn?text(config?.accountUuid):null,email:reveal&&status.loggedIn?text(status.email)??text(config?.emailAddress):null};
 },
 "codex-app":async(ports,places)=>accountReaders["codex-cli"](ports,places),
 "codex-cli":async({file,environment,reveal},places)=>{
  const auth=parse(await file(places.P.join(environment.CODEX_HOME??places.P.join(places.home,".codex"),"auth.json"))??"null");
  if(auth===null)return {signedIn:false,plan:null,account:null,email:null};
  const token=claims(auth.tokens?.id_token),openai=token?.["https://api.openai.com/auth"]??{},key=typeof auth.OPENAI_API_KEY==="string"&&auth.OPENAI_API_KEY.length>0;
  return {signedIn:token!==null||key,plan:token===null?key?"api-key":null:planOf(openai.chatgpt_plan_type),account:text(openai.chatgpt_user_id)??text(token?.sub),email:reveal?text(token?.email):null};
 },
 "antigravity-app":async({run,file,platform,reveal},places)=>{
  const signedIn=await keychain(run,platform,"gemini","antigravity"),login=text(parse(await file(places.P.join(places.data,"Antigravity","app_storage.json"))??"null")?.["agy.onboarding.lastLoginUsername"]);
  return {signedIn,plan:null,account:signedIn===true&&login!==null?login.toLowerCase():null,email:reveal&&signedIn!==false?login:null};
 },
 "antigravity-cli":async(ports,places)=>accountReaders["antigravity-app"](ports,places),
 "cursor-app":async({sqlite,exists,reveal},places)=>{
  const db=places.P.join(places.data,"Cursor","User","globalStorage","state.vscdb");
  const rows=exists(db)?await sqlite(db,"cursor-account"):null;
  if(rows===null)return {signedIn:null,plan:null,account:null,email:null};
  const value=key=>text(rows.find(row=>row.key===key)?.v),signedIn=Number(value("cursorAuth/accessToken")??0)>0;
  return {signedIn,plan:signedIn?planOf(value("cursorAuth/stripeMembershipType")):null,account:signedIn?value("cursorAuth/stripeMembershipAuthId")??value("adminSettings.cachedAuthId"):null,email:reveal&&signedIn?text((await sqlite(db,"cursor-email"))?.[0]?.v):null};
 },
 "cursor-cli":async({run,file,platform},places)=>{
  const files=[places.P.join(places.data,"cursor","auth.json"),places.P.join(places.home,".config","cursor","auth.json")];
  for(const path of files){const auth=parse(await file(path)??"null");if(typeof auth?.accessToken==="string"&&auth.accessToken.length>0)return {signedIn:true,plan:null,account:null,email:null};}
  const stored=await keychain(run,platform,"cursor-access-token",platform==="macos"?"cursor-user":undefined);
  return {signedIn:stored===null&&platform==="linux"?false:stored,plan:null,account:null,email:null};
 }
};

const providerOf=id=>accountsCatalogV1.find(row=>row.id===id).provider;

const presenceOf=async(id,ports,places,windows)=>{
 const row=accountsCatalogV1.find(entry=>entry.id===id),supported=row.platforms.includes(ports.platform);
 if(!supported)return {supported,installed:false,version:null,path:null};
 const found=row.kind==="cli"?await cliOf(id,ports,places,ports.platform,ports.environment):ports.platform==="macos"?await macApp(id,ports,places):ports.platform==="windows"?{installed:typeof windows[id]==="string",version:versionOf(windows[id],/^(\S+)$/u)}:await linuxApp(id,ports,places);
 return {supported,installed:found.installed,version:found.installed?found.version:null,path:found.path??null};
};

const readTool=async(id,ports,places,windows)=>{
 const presence=await presenceOf(id,ports,places,windows),empty={id,supported:presence.supported,installed:false,version:null,signedIn:null,plan:null,fingerprint:null,email:null};
 if(!presence.installed)return empty;
 const account=await accountReaders[id](ports,places,presence).catch(()=>({signedIn:null,plan:null,account:null,email:null}));
 return {...empty,installed:true,version:presence.version,signedIn:account.signedIn,plan:account.signedIn===true?account.plan:null,fingerprint:account.signedIn===true?accountFingerprintV1(ports.salt,providerOf(id),account.account):null,email:account.signedIn===false?null:account.email??null};
};

const portsOf=input=>({platform:process.platform==="darwin"?"macos":process.platform==="win32"?"windows":"linux",nowMs:Date.now(),run:runAccountsCommandV1,file:read,exists,list,sqlite:querySqliteV1,environment:process.env,salt:null,reveal:false,...input});

const windowsApps=async ports=>{
 if(ports.platform!=="windows")return {};
 const places=placesOf("windows",ports.environment),apps=Object.fromEntries(Object.entries(APPS).map(([id,row])=>[id,{paths:row.windows.map(parts=>places.P.join(places.local,...parts)),uninstall:row.uninstall,appx:row.appx??null}]));
 return parse(await ports.run("powershell",["-NoProfile","-NonInteractive","-Command",WINDOWS_APPS(apps)],accountsPolicyV1.commandMs*2)??"null")??{};
};

/** 🔎️ Whether one tool exists for this platform and is installed, and its version, by the same rules as the record (no account is read); the ports are those of `readAccountsV1`. */
export async function detectToolV1(input){
 if(!accountsCatalogV1.some(row=>row.id===input?.id))throw Error("Unknown tool");
 const ports=portsOf(input),places=placesOf(ports.platform,ports.environment),{supported,installed,version}=await presenceOf(input.id,ports,places,await windowsApps(ports));
 return {id:input.id,supported,installed,version};
}

/** 🔐️ The tool accounts of this machine (schema `🧬️accounts.json`) from local read-only signals; every port (`run`, `file`, `exists`, `list`, `sqlite`, `environment`) is replaceable by tests and `salt` (the fleet salt, `null` without store) keys the fingerprints. Never holds an email: a record that would contain `@` is refused. */
export async function readAccountsV1(input){
 if(!ORIGIN.test(input?.origin??""))throw Error(`Declared fleet origin required: ${redactAccountsV1(input?.origin)}`);
 const ports=portsOf({...input,reveal:false}),places=placesOf(ports.platform,ports.environment),windows=await windowsApps(ports);
 const tools=await Promise.all(accountsCatalogV1.map(row=>readTool(row.id,ports,places,windows)));
 const record={version:1,origin:input.origin,platform:ports.platform,tools:tools.map(({id,supported,installed,version,signedIn,plan,fingerprint})=>({id,supported,installed,version,signedIn,plan,fingerprint})),atMs:ports.nowMs};
 return assertAccountsPrivateV1(record);
}

/** 👁️ The email one tool's own local config holds for its signed-in account (schema `🧬️accounts.json#/$defs/reveal`), read live for the local client only; never written, published or logged. */
export async function revealAccountV1(input){
 if(!accountsCatalogV1.some(row=>row.id===input?.id))throw Error("Unknown tool");
 const ports=portsOf({...input,reveal:true}),places=placesOf(ports.platform,ports.environment),windows=await windowsApps(ports);
 return {id:input.id,email:(await readTool(input.id,ports,places,windows)).email};
}

/** 🛡️ Answers the record unchanged when its JSON holds no `@`, otherwise refuses it without repeating its content. */
export function assertAccountsPrivateV1(record){
 if(JSON.stringify(record).includes("@"))throw Error("The accounts record would hold an email-like value and is refused");
 return record;
}

/** 🧂️ The fleet salt of the fingerprints at `<store>/v1/fleet/accounts-salt`, created once (exclusive create, the first writer wins). */
export async function readAccountsSaltV1({storeRoot}){
 const path=join(storeRoot,...accountsPolicyV1.salt.split("/")),found=text(await read(path));
 if(found!==null)return found;
 await mkdir(dirname(path),{recursive:true});
 await writeFile(path,`${randomBytes(32).toString("hex")}\n`,{flag:"wx",mode:0o644}).catch(error=>{if(error?.code!=="EEXIST")throw error;});
 return text(await read(path));
}

/** 📣️ Publishes the record atomically (temporary file, then rename) after the privacy check and returns the path. */
export async function publishAccountsV1({storeRoot,accounts}){
 assertAccountsPrivateV1(accounts);
 const path=accountsPathV1(storeRoot,accounts.origin),temporary=`${path}.${process.pid}-${randomUUID()}.tmp`;
 await mkdir(dirname(path),{recursive:true});
 try{await writeFile(temporary,`${JSON.stringify(accounts,null,1)}\n`,{mode:0o644});await rename(temporary,path);}catch(error){await rm(temporary,{force:true}).catch(()=>{});throw error;}
 return path;
}

/** 📚️ The published records of a store by origin; a record of another origin or version, an unreadable one or one holding `@` is left out. */
export async function readFleetAccountsV1({storeRoot}){
 const folders=await readdir(join(storeRoot,"v1","origins"),{withFileTypes:true}).catch(()=>[]),found={};
 await Promise.all(folders.filter(entry=>entry.isDirectory()&&ORIGIN.test(entry.name)).map(async entry=>{
  const raw=await read(accountsPathV1(storeRoot,entry.name)),row=raw===null||raw.includes("@")?null:parse(raw);
  if(row?.version===1&&row.origin===entry.name&&Number.isSafeInteger(row.atMs)&&Array.isArray(row.tools))found[entry.name]=row;
 }));
 return found;
}

/** 🔁️ Publishes the record now and every `publishMs` until `signal` aborts; `target()` names `{storeRoot, origin}` or `undefined` while unknown, `failed` hears a failed round with a redacted error. */
export function startAccountsPublisherV1({target,signal,policy=accountsPolicyV1,failed=()=>{},read=readAccountsV1,publish=publishAccountsV1,salt=readAccountsSaltV1}){
 const round=async()=>{
  const where=target();
  if(where?.storeRoot===undefined||where.origin===undefined||signal?.aborted===true)return;
  try{await publish({storeRoot:where.storeRoot,accounts:await read({origin:where.origin,salt:await salt({storeRoot:where.storeRoot}).catch(()=>null)})});}catch(error){failed(Error(redactAccountsV1(error?.message??error)));}
 };
 const timer=setInterval(()=>void round(),policy.publishMs);
 timer.unref();
 signal?.addEventListener("abort",()=>clearInterval(timer),{once:true});
 return round();
}

/** 🗺️ Where to sign in, one row per published origin and tool: `unsupported`, `install`, `login`, `unknown` (installed, no local signal) or `ok`, with the catalog's sign-in step, the plan, the fingerprint and whether the record is older than `staleMs`. */
export function fleetLoginsV1(fleet,{nowMs=Date.now(),staleMs=accountsPolicyV1.staleMs}={}){
 return Object.keys(fleet).sort((left,right)=>left.localeCompare(right,"en",{numeric:true})).flatMap(origin=>{
  const record=fleet[origin],stale=nowMs-record.atMs>staleMs;
  return accountsCatalogV1.map(row=>{
   const tool=record.tools.find(entry=>entry.id===row.id);
   const state=tool===undefined||!tool.supported?"unsupported":!tool.installed?"install":tool.signedIn===true?"ok":tool.signedIn===false?"login":"unknown";
   return {origin,platform:record.platform,id:row.id,name:row.name,state,version:tool?.version??null,plan:tool?.plan??null,fingerprint:tool?.fingerprint??null,login:row.login,stale,atMs:record.atMs};
  });
 });
}

const STATES={ok:["signed in","angemeldet"],login:["sign in","anmelden"],install:["install (readiness loop)","installieren (Bereitschaftsschleife)"],unknown:["installed, sign-in not readable","installiert, Anmeldung nicht lesbar"],unsupported:["not available","nicht verfügbar"]};

/** 📝️ The sign-in table of the fleet as Markdown in `language` (en or de): one line per origin and tool that needs a step, the signed-in tools with plan and fingerprint after it. */
export function fleetLoginsMarkdownV1(rows,language){
 if(language!=="en"&&language!=="de")throw Error("Language en or de required / Sprache en oder de erforderlich");
 const index=language==="de"?1:0,head=language==="de"?["Maschine","Werkzeug","Version","Zustand","Wo anmelden","Tarif","Fingerabdruck"]:["Machine","Tool","Version","State","Where to sign in","Plan","Fingerprint"];
 const line=cells=>`| ${cells.map(cell=>String(cell).replaceAll("|","\\|")).join(" | ")} |`;
 const order=["login","install","unknown","ok"],shown=rows.filter(row=>row.state!=="unsupported").sort((left,right)=>order.indexOf(left.state)-order.indexOf(right.state)||left.origin.localeCompare(right.origin,"en",{numeric:true}));
 return [line(head),line(head.map(()=>"---")),...shown.map(row=>line([`semio-${row.origin}${row.stale?language==="de"?" (veraltet)":" (stale)":""}`,row.name,row.version??"–",STATES[row.state][index],row.state==="ok"?"–":row.state==="install"?(language==="de"?"danach: ":"then: ")+row.login[language]:row.login[language],row.plan??"–",row.fingerprint??"–"]))].join("\n");
}

const machineOf=start=>{
 for(let folder=resolve(start);;folder=dirname(folder)){
  const file=join(folder,".cache","f","machine.json");
  if(existsSync(file))return file;
  if(dirname(folder)===folder)return null;
 }
};

if(process.argv[1]&&pathToFileURL(resolve(process.argv[1])).href===import.meta.url){
 const [command,...rest]=process.argv.slice(2),flag=name=>{const at=rest.indexOf(name);return at>=0?rest[at+1]:undefined;};
 const machine=parse(await read(machineOf(process.env.SEMIO_WORKSPACE_ROOT??process.cwd())??"")??"null");
 const origin=flag("--origin")??machine?.originId,named=rest[0]!==undefined&&!rest[0].startsWith("--")&&command!=="reveal"?resolve(rest[0]):undefined,storeRoot=named??(command==="publish"&&typeof machine?.storeRoot==="string"?machine.storeRoot:undefined);
 const say=value=>process.stdout.write(`${typeof value==="string"?value:JSON.stringify(value)}\n`,()=>process.exit(0));
 try{
  if(command==="logins"&&storeRoot!==undefined)say(fleetLoginsMarkdownV1(fleetLoginsV1(await readFleetAccountsV1({storeRoot})),flag("--language")??process.env.SEMIO_LANGUAGE));
  else if(command==="reveal"&&rest[0]!==undefined)say(await revealAccountV1({id:rest[0]}));
  else if(["show","view","publish"].includes(command)&&typeof origin==="string"&&ORIGIN.test(origin)){
   const root=storeRoot??(command==="view"&&typeof machine?.storeRoot==="string"?machine.storeRoot:undefined),salt=root===undefined?null:await readAccountsSaltV1({storeRoot:root}).catch(()=>null),accounts=await readAccountsV1({origin,salt});
   if(command==="publish"&&storeRoot!==undefined)await publishAccountsV1({storeRoot,accounts});
   say(command==="view"?{accounts,catalog:accountsCatalogV1}:accounts);
  }else{process.stderr.write("usage: accounts.mjs show|view|publish [<storeRoot>] [--origin <origin>] | reveal <tool> | logins <storeRoot> --language en|de\n");process.exitCode=2;}
 }catch(error){process.stderr.write(`${redactAccountsV1(error?.message??error)}\n`);process.exitCode=1;}
}
