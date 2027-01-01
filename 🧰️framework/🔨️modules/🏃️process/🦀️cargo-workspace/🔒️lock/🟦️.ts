import{createHash,randomBytes}from"node:crypto";
import{existsSync,mkdirSync,readdirSync,readFileSync,renameSync,rmSync,statSync,writeFileSync}from"node:fs";
import{dirname,isAbsolute,join,relative,resolve,sep}from"node:path";
import{runtimeParseTomlV1}from"../../../../📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";
import{validateJsonSchemaSubset}from"../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};
import{cargoLockPathOnlyV1,cargoLockTextsV1,schema as lockedSchema}from"./🧷️locked-arguments/🟦️.ts";

const policy=schema.definitions.Policy.const,messages=schema.definitions.Messages.const;
const stale=policy.staleMarkers.map(marker=>new RegExp(marker,"u")),missing=policy.missingCrateMarkers.map(marker=>new RegExp(marker,"u")),absentPath=policy.missingPathManifestMarkers.map(marker=>new RegExp(marker,"u"));
const digest=(bytes:Uint8Array|string):string=>createHash("sha256").update(bytes).digest("hex");
const fileDigest=(path:string):string|null=>{try{return digest(readFileSync(path));}catch{return null;}};

export type CargoLockLanguageV1="en"|"de";
export type CargoLockOutcomeV1="current"|"refreshed";
/** 📜️ Carries one finished Cargo child of the lock refresh with its separated streams. */
export type CargoLockRunV1=Readonly<{status:number|null;signal?:string|null;stdout:string;stderr:string}>;
/** 🔌️ Supplies the only effects of the lock refresh: the caller's Cargo environment, its per-workspace try-lease, bounded waiting and reporting. */
export interface CargoLockPortV1{
 run(args:readonly string[],capture?:"diagnostic"):Promise<CargoLockRunV1>;
 tryHold(resource:string):Promise<Readonly<{release():void}>|null>;
 pause(milliseconds:number):Promise<void>;
 report(line:string):void;
 ensureRegistry?():Promise<number>;
 restoreRegistry?(lockContents:string,home:string,offline:boolean):Promise<void>;
}
export type CargoLockRequestV1=Readonly<{workspaceRoot:string;manifest:string;receiptDirectory:string|null;language:CargoLockLanguageV1;offline:boolean;force:boolean;refresh?:boolean;immutable?:boolean}>;

/** 🧾️ Retains separated original resolver streams within the authored Unicode character and line bounds. */
export interface CargoLockDiagnosticV1{readonly version:1;readonly status:number|null;readonly signal:string|null;readonly stderr:string;readonly stdout:string;readonly truncated:boolean}
/** ✂️ Stops at complete Unicode code points and original line boundaries without expanding the full captured stream. */
function boundedDiagnosticV1(value:string,maximumCharacters=policy.diagnosticCharacters,maximumLines=policy.diagnosticLines):string{let end=0,characters=0,lines=0;for(const point of value){if(characters===maximumCharacters||lines===maximumLines)break;end+=point.length;characters++;if(point==="\n")lines++;}return value.slice(0,end);}
/** 🚫️ Refuses a lock refresh that cannot converge and names the unresolvable crate in both languages. */
export class CargoLockRefusedV1 extends Error{
 readonly crate:string|null;
 readonly diagnostic:CargoLockDiagnosticV1;
 readonly texts:Readonly<Record<CargoLockLanguageV1,string>>;
 constructor(language:CargoLockLanguageV1,crate:string|null,texts:Readonly<Record<CargoLockLanguageV1,string>>,diagnostic:CargoLockDiagnosticV1){super(texts[language],{cause:diagnostic});this.name="CargoLockRefused";this.crate=crate;this.texts=texts;this.diagnostic=diagnostic;}
}

const fill=(template:string,values:Readonly<Record<string,string|number>>):string=>template.replace(/\{([A-Za-z]+)\}/gu,(_,name:string)=>String(values[name]??""));
const text=(key:keyof typeof messages,language:CargoLockLanguageV1,values:Readonly<Record<string,string|number>>):string=>fill(messages[key][language],values);

const readLockText=(path:string):string|null=>{try{return readFileSync(path,"utf8");}catch{return null;}};
const restoreLockText=(path:string,text:string|null):void=>{
 if(text===null){rmSync(path,{force:true});return;}
 if(readLockText(path)===text)return;
 const temporary=path+"."+randomBytes(6).toString("hex");writeFileSync(temporary,text);renameSync(temporary,path);
};

/** 🔐️ Tells whether a Cargo failure says its lockfile lags the manifests while `--locked` forbade the update. */
export function cargoLockStaleOutputV1(output:string):boolean{return stale.some(pattern=>pattern.test(output));}
/** 🔒️ Tells whether any failure of a Cargo child, in its message or its streams, is a stale lockfile. */
export function cargoLockStaleFailureV1(error:unknown):boolean{return cargoLockStaleOutputV1(error instanceof Error?error.message:String(error));}
/** 🕳️ Names the manifest a path dependency points at when that file does not exist, or null: such a failure is not a missing registry crate and no network access cures it. */
export function cargoLockMissingPathManifestV1(output:string):string|null{for(const pattern of absentPath){const match=pattern.exec(output);if(match?.[1])return match[1];}return null;}
/** 🔎️ Names the crate a failed resolution could not find, or null when the failure names none. */
export function cargoLockMissingCrateV1(output:string):string|null{for(const pattern of missing){const match=pattern.exec(output);if(match?.[1])return match[1];}return null;}

/** 🧾️ Locates the receipt of one selected manifest inside the receipt directory. */
export function cargoLockReceiptPathV1(directory:string,workspaceRoot:string,manifest:string):string{return join(directory,digest(JSON.stringify([resolve(workspaceRoot),resolve(manifest)]))+policy.receiptSuffix);}

/** ✅️ Holds only while every recorded manifest and the lockfile still have their recorded bytes. */
export function cargoLockReceiptCurrentV1(path:string):boolean{
 let value:unknown;try{value=JSON.parse(readFileSync(path,"utf8"));}catch{return false;}
 if(validateJsonSchemaSubset(schema.definitions.Receipt,value,schema).length)return false;
 const receipt=value as Readonly<{lock:Readonly<{path:string;sha256:string}>;manifests:readonly Readonly<{path:string;sha256:string}>[]}>;
 return[receipt.lock,...receipt.manifests].every(row=>fileDigest(row.path)===row.sha256);
}

/** 🧭️ Collects the manifests whose bytes decide a workspace lockfile: members, their path dependencies, every owning workspace root and the Cargo configuration. */
export function cargoLockManifestsV1(workspaceRoot:string,members:readonly string[]):string[]{
 const documents=new Map<string,any>();
 const read=(path:string):any=>{let value=documents.get(path);if(value===undefined){try{value=runtimeParseTomlV1(readFileSync(path,"utf8"));}catch{value=null;}documents.set(path,value);}return value;};
 const owner=(manifest:string):string|null=>{if(read(manifest)?.workspace!==undefined)return manifest;for(let directory=dirname(dirname(manifest));;directory=dirname(directory)){const candidate=join(directory,"Cargo.toml");if(existsSync(candidate)&&read(candidate)?.workspace!==undefined)return candidate;if(dirname(directory)===directory)return null;}};
 const entries=(table:any,base:string):string[]=>Object.values(table??{}).flatMap(entry=>entry&&typeof entry==="object"&&typeof(entry as any).path==="string"?[join(base,(entry as any).path,"Cargo.toml")]:[]);
 const paths=(document:any,base:string):string[]=>{
  const groups=[document,...Object.values(document?.target??{})] as any[];
  return[...groups.flatMap(group=>policy.dependencyTables.flatMap(kind=>entries(group?.[kind],base))),...entries(document?.workspace?.dependencies,base),...Object.values(document?.patch??{}).flatMap(registry=>entries(registry,base))];
 };
 const seen=new Set<string>(),queue=[...members];
 while(queue.length){
  const manifest=queue.pop()!;if(seen.has(manifest))continue;seen.add(manifest);if(!existsSync(manifest))continue;
  const root=owner(manifest);if(root)queue.push(root);queue.push(...paths(read(manifest),dirname(manifest)));
 }
 return[...seen,...policy.extraInputs.map(name=>join(workspaceRoot,name))].filter(path=>existsSync(path)).sort();
}

/** 🧷️ Collects the manifest edges that can select a staged lock owner, with exact workspace path inheritance. */
export function cargoLockOwnerInputsV1(workspaceRoot:string,members:readonly string[],checkoutRoot=workspaceRoot,documents=new Map<string,unknown>()):string[]{
 const inputs=new Set<string>(),packages=new Set<string>();
 const queue=members.map(path=>resolve(path));
 const read=(path:string):any=>{
  if(!documents.has(path)){
   try{documents.set(path,runtimeParseTomlV1(readFileSync(path,"utf8")));}
   catch(error){
    if((error as NodeJS.ErrnoException).code!=="ENOENT")throw new Error("Cannot read Cargo lock input "+path,{cause:error});
    documents.set(path,null);
   }
  }
  return documents.get(path);
 };
 const owner=(manifest:string,document:any):string|null=>{
  if(document?.workspace!==undefined)return manifest;
  if(typeof document?.package?.workspace==="string"){
   const declared=resolve(dirname(manifest),document.package.workspace,"Cargo.toml");
   if(read(declared)?.workspace===undefined)throw new Error("Missing declared Cargo workspace "+declared+" for "+manifest);
   return declared;
  }
  for(let directory=dirname(dirname(manifest));;directory=dirname(directory)){
   const candidate=join(directory,"Cargo.toml");
   if(read(candidate)?.workspace!==undefined)return candidate;
   if(dirname(directory)===directory)return null;
  }
 };
 const enqueue=(entry:any,base:string):void=>{
  if(typeof entry?.path==="string")queue.push(resolve(base,entry.path,"Cargo.toml"));
 };
 const overrides=(document:any,base:string):void=>{
  for(const registry of Object.values(document?.patch??{}))for(const entry of Object.values(registry as Record<string,unknown>))enqueue(entry,base);
  for(const entry of Object.values(document?.replace??{}))enqueue(entry,base);
 };
 const retain=(manifest:string,document:any):void=>{
  if(inputs.has(manifest)||!existsSync(manifest))return;
  inputs.add(manifest);
  overrides(document,dirname(manifest));
 };
 const directories=new Set([resolve(checkoutRoot)]);
 const checkout=resolve(checkoutRoot),workspace=resolve(workspaceRoot),inside=relative(checkout,workspace);
 for(let directory=workspace;;directory=dirname(directory)){
  directories.add(directory);
  if(directory===checkout||isAbsolute(inside)||inside===".."||inside.startsWith(".."+sep))break;
 }
 const configurations:string[]=[];
 for(const directory of directories)for(const name of policy.extraInputs){
  const path=join(directory,name);
  if(!existsSync(path))continue;
  if(name.startsWith(".cargo/"))configurations.push(path);else inputs.add(path);
 }
 while(configurations.length){
  const path=configurations.pop()!;
  if(inputs.has(path))continue;
  inputs.add(path);
  const config=read(path),base=dirname(dirname(path));
  overrides(config,base);
  if(Array.isArray(config?.paths))for(const replacement of config.paths)if(typeof replacement==="string")queue.push(resolve(base,replacement,"Cargo.toml"));
  if(Array.isArray(config?.include))for(const entry of config.include){
   const include=typeof entry==="string"?entry:entry?.path;
   if(typeof include==="string"&&include.endsWith(".toml"))configurations.push(resolve(dirname(path),include));
  }
 }
 while(queue.length){
  const manifest=queue.pop()!;
  if(packages.has(manifest))continue;
  packages.add(manifest);
  const document=read(manifest);
  if(document===null){inputs.add(manifest);continue;}
  const workspace=owner(manifest,document),definition=workspace===null?null:read(workspace);
  retain(manifest,document);
  if(workspace!==null)retain(workspace,definition);
  const groups=[document,...Object.values(document?.target??{})] as any[];
  for(const group of groups)for(const kind of policy.dependencyTables)for(const [name,value] of Object.entries(group?.[kind]??{})){
   const entry=value as {workspace?:boolean;path?:string} | null;
   if(entry?.workspace===true){
    const dependencies=definition?.workspace?.dependencies;
    if(workspace===null||!dependencies||!Object.hasOwn(dependencies,name))throw new Error("Missing inherited Cargo dependency "+name+" for "+manifest);
    enqueue(dependencies[name],dirname(workspace));
   }
   enqueue(entry,dirname(manifest));
  }
 }
 return [...inputs].sort();
}

/** 🧹️ Drops the duplicate package rows of a lockfile text: a repeated registry row keeps its first copy, a repeated path row loses every copy because Cargo regenerates it from the manifests. Returns the repaired text and the dropped names, or null text when nothing was repeated.
 * @see https://doc.rust-lang.org/cargo/guide/cargo-toml-vs-cargo-lock.html */
export function cargoLockDeduplicatedV1(content:string):Readonly<{text:string|null;dropped:readonly string[]}>{
 const parts=content.split(/^(?=\[\[package\]\]$)/mu),field=(part:string,key:string):string=>new RegExp("^"+key+" = \"([^\"]*)\"$","mu").exec(part)?.[1]??"";
 const identity=(part:string):string|null=>part.startsWith("[[package]]")?JSON.stringify([field(part,"name"),field(part,"version"),field(part,"source")]):null;
 const counts=new Map<string,number>();for(const part of parts){const key=identity(part);if(key!==null)counts.set(key,(counts.get(key)??0)+1);}
 const seen=new Set<string>(),dropped=new Set<string>();
 const kept=parts.filter(part=>{const key=identity(part);if(key===null||counts.get(key)===1)return true;dropped.add(field(part,"name"));if(JSON.parse(key)[2]===""||seen.has(key))return false;seen.add(key);return true;});
 return Object.freeze({text:dropped.size?kept.join(""):null,dropped:Object.freeze([...dropped].sort())});
}
/** 🩹️ Rewrites the lockfile atomically without its duplicate package rows so that Cargo can parse and refresh it again. */
function repairCargoLockV1(path:string):readonly string[]{
 let content:string;try{content=readFileSync(path,"utf8");}catch{return[];}
 const {text:repaired,dropped}=cargoLockDeduplicatedV1(content);if(repaired===null)return[];
 const temporary=path+"."+randomBytes(6).toString("hex");writeFileSync(temporary,repaired);renameSync(temporary,path);return dropped;
}

const probe=(manifest:string):string[]=>["update","--workspace","--locked","--offline","--manifest-path",manifest];
const detail=(run:CargoLockRunV1):string=>{const line=(run.stderr+"\n"+run.stdout).split("\n").find(row=>row.startsWith("error"))??"";return boundedDiagnosticV1(run.signal?(line?`${run.signal}: ${line}`:run.signal):line,policy.detailCharacters,1);};

/** 🚫️ Builds the bilingual refusal of one finished Cargo child with its bounded separated streams. */
function cargoLockRefusalV1(language:CargoLockLanguageV1,key:keyof typeof messages|"outOfDate"|"registryChanged",crate:string|null,values:Readonly<Record<string,string|number>>,run:CargoLockRunV1,manifest?:string):CargoLockRefusedV1{
 const stderr=boundedDiagnosticV1(run.stderr),stdout=boundedDiagnosticV1(run.stdout),diagnostic:CargoLockDiagnosticV1=Object.freeze({version:1,status:run.status,signal:run.signal??null,stderr,stdout,truncated:stderr!==run.stderr||stdout!==run.stdout});
 return new CargoLockRefusedV1(language,crate,key==="outOfDate"||key==="registryChanged"?cargoLockTextsV1(key,String(values.workspace),manifest!):{en:text(key,"en",values),de:text(key,"de",values)},diagnostic);
}

/** ♻️ Verifies that the lockfile of the workspace owning `manifest` is current with every manifest it depends on, once per manifest set, under a per-workspace try-lease; a lock that lags only in workspace path crates is refreshed by the minimal offline `cargo metadata` and kept when no registry or git entry changed, otherwise it is restored and refused with the lock command in both languages. Only `refresh` (the explicit lock operation) runs the full update. */
export async function ensureCargoLockV1(request:CargoLockRequestV1,port:CargoLockPortV1):Promise<CargoLockOutcomeV1>{
 const manifest=resolve(request.manifest),receipt=request.receiptDirectory===null?null:cargoLockReceiptPathV1(request.receiptDirectory,request.workspaceRoot,manifest);
 const current=():boolean=>receipt!==null&&cargoLockReceiptCurrentV1(receipt);
 if(!request.force&&current())return"current";
 const located=await port.run(["locate-project","--workspace","--message-format","plain","--manifest-path",manifest]),owner=located.status===0&&located.stdout.trim()?located.stdout.trim().split("\n")[0]!:manifest,workspace=dirname(owner);
 const record=async():Promise<void>=>{
  if(receipt===null)return;
  try{
   const listing=await port.run(["metadata","--no-deps","--format-version=1","--offline",...(request.refresh?[]:["--locked"]),"--manifest-path",manifest]);if(listing.status!==0)return;
   const members=(JSON.parse(listing.stdout) as{packages:{manifest_path:string}[]}).packages.map(row=>row.manifest_path),lock=join(workspace,"Cargo.lock"),lockDigest=fileDigest(lock);if(lockDigest===null)return;
   const manifests=cargoLockManifestsV1(request.workspaceRoot,[owner,...members]).map(path=>({path,sha256:fileDigest(path)})).filter((row):row is{path:string;sha256:string}=>row.sha256!==null);
   mkdirSync(dirname(receipt),{recursive:true});const temporary=receipt+"."+randomBytes(6).toString("hex");writeFileSync(temporary,JSON.stringify({version:1,lock:{path:lock,sha256:lockDigest},manifests}));renameSync(temporary,receipt);rmSync(temporary,{force:true});
  }catch{}
 };
 const refuse=(crate:string|null,run:CargoLockRunV1):CargoLockRefusedV1=>{
  const output=run.stderr+"\n"+run.stdout,absent=cargoLockMissingPathManifestV1(output),key=run.status===null?"interrupted":absent!==null?"missingPathManifest":!request.refresh&&cargoLockStaleOutputV1(output)?"outOfDate":crate===null?"failed":request.offline?"unresolvableOffline":"unresolvable";
  return cargoLockRefusalV1(request.language,key,crate,{workspace,crate:absent??crate??"",detail:detail(run)},run,manifest);
 };
 if(located.status===null)throw refuse(null,located);
 const refresh=async():Promise<CargoLockOutcomeV1>=>{
  if(!request.force&&current())return"current";
  if(!request.refresh||request.immutable){
   let checked=await port.run(probe(manifest));
   if(request.immutable&&checked.status!==0&&checked.status!==null&&!checked.signal&&!request.offline&&port.ensureRegistry&&new RegExp(policy.coldRegistryMarker,"u").test(checked.stderr+"\n"+checked.stdout)){if(await port.ensureRegistry()>0)checked=await port.run(probe(manifest));}
   if(checked.status===0){await record();return"current";}
   if(checked.status===null||request.immutable)throw refuse(cargoLockMissingCrateV1(checked.stderr+"\n"+checked.stdout),checked);
    const lock=join(workspace,"Cargo.lock"),before=readLockText(lock);let after:string|null;
    try{
     let minimal=await port.run([...lockedSchema.definitions.Policy.const.pathOnly.refreshArguments,manifest],"diagnostic");
     if(minimal.status!==0&&minimal.status!==null&&!minimal.signal&&!request.offline&&port.ensureRegistry&&new RegExp(policy.coldRegistryMarker,"u").test(minimal.stderr+"\n"+minimal.stdout)){
      const provisional=readLockText(lock);if(provisional!==before&&!cargoLockPathOnlyV1(before??"",provisional??""))throw cargoLockRefusalV1(request.language,"registryChanged",null,{workspace},minimal,manifest);
      const refreshing=lockedSchema.definitions.Policy.const.pathOnly.refreshArguments as readonly string[],staleRegistry=(run:CargoLockRunV1):boolean=>run.status!==0&&run.status!==null&&!run.signal&&new RegExp(policy.staleRegistryMarker,"u").test(run.stderr+"\n"+run.stdout);let fetched=0,online=false;
      try{fetched=await port.ensureRegistry();}catch(error){
       if(!(error instanceof CargoLockRefusedV1&&cargoLockStaleOutputV1(error.diagnostic.stderr+"\n"+error.diagnostic.stdout)))throw error;
       online=true;
      }
      if(!online&&fetched>0)minimal=await port.run([...refreshing,manifest],"diagnostic");
      if(online||staleRegistry(minimal)){
       const provisional=readLockText(lock);if(provisional!==before&&!cargoLockPathOnlyV1(before??"",provisional??""))throw cargoLockRefusalV1(request.language,"registryChanged",null,{workspace},minimal,manifest);
       minimal=await port.run([...refreshing.filter(word=>word!=="--offline"),manifest],"diagnostic");
      }
     }
     if(minimal.status!==0)throw refuse(cargoLockMissingCrateV1(minimal.stderr+"\n"+minimal.stdout),minimal);
     after=readLockText(lock);
     if(after!==before&&!cargoLockPathOnlyV1(before??"",after??""))throw cargoLockRefusalV1(request.language,"registryChanged",null,{workspace},minimal,manifest);
     const verified=await port.run(probe(manifest));if(verified.status!==0)throw refuse(cargoLockMissingCrateV1(verified.stderr+"\n"+verified.stdout),verified);
    }catch(error){try{restoreLockText(lock,before);}catch(restore){throw new AggregateError([error,restore],"Cargo lock verification failed and original lock restoration failed");}throw error;}
   await record();if(after===before)return"current";port.report(text("refreshed",request.language,{workspace}));return"refreshed";
  }
  const dropped=repairCargoLockV1(join(workspace,"Cargo.lock"));if(dropped.length)port.report(text("deduplicated",request.language,{workspace,count:dropped.length}));
  const first=await port.run(probe(manifest));if(first.status===0){await record();return"current";}
  if(first.status===null)throw refuse(null,first);
  port.report(text("refreshing",request.language,{workspace}));
  const resolveLock=async():Promise<void>=>{
   let update=await port.run(["update","--workspace","--offline","--manifest-path",manifest]);
   if(update.status!==0){
    const crate=cargoLockMissingCrateV1(update.stderr+"\n"+update.stdout);if(update.status===null||crate===null||request.offline||cargoLockMissingPathManifestV1(update.stderr+"\n"+update.stdout)!==null)throw refuse(crate,update);
    port.report(text("online",request.language,{workspace,crate}));
    update=await port.run(["update","--workspace","--manifest-path",manifest]);if(update.status!==0)throw refuse(cargoLockMissingCrateV1(update.stderr+"\n"+update.stdout)??crate,update);
   }
  };
  await resolveLock();let verified=await port.run(probe(manifest));
  if(verified.status!==0&&verified.status!==null&&!verified.signal&&cargoLockStaleOutputV1(verified.stderr+"\n"+verified.stdout)){await resolveLock();verified=await port.run(probe(manifest));}
  if(verified.status!==0)throw refuse(cargoLockMissingCrateV1(verified.stderr+"\n"+verified.stdout),verified);
  await record();port.report(text("refreshed",request.language,{workspace}));return"refreshed";
 };
 const resource=policy.resourcePrefix+workspace,started=Date.now();let reported=started;
 for(;;){
  const hold=await port.tryHold(resource);
  if(hold){try{return await refresh();}finally{hold.release();}}
  if(!request.force&&current())return"current";
  const now=Date.now();if(now-reported>=policy.waitingReportMilliseconds){reported=now;port.report(text("waiting",request.language,{workspace,seconds:Math.round((now-started)/1000)}));}
  await port.pause(policy.pollMilliseconds);
 }
}

/** 🔐️ The `(name, version)` of every registry package a lockfile text pins, sorted and unique; path and git packages are not the registry's. */
export function cargoLockedArchivesV1(content:string):readonly(readonly[string,string])[]{
 const field=(part:string,key:string):string=>new RegExp("^"+key+" = \"([^\"]*)\"$","mu").exec(part)?.[1]??"",order=(left:string,right:string):number=>left<right?-1:left>right?1:0;
 const rows=content.split(/^(?=\[\[package\]\]$)/mu).filter(part=>part.startsWith("[[package]]")&&/^(?:registry|sparse)\+/u.test(field(part,"source"))).map(part=>[field(part,"name"),field(part,"version")] as const).sort((left,right)=>order(left[0],right[0])||order(left[1],right[1]));
 return rows.filter((row,at)=>at===0||row[0]!==rows[at-1]![0]||row[1]!==rows[at-1]![1]);
}

const indexEntry=(name:string):string=>{const letters=Array.from(name.toLowerCase()),lower=letters.join(""),part=(from:number,to:number)=>letters.slice(from,to).join("");return letters.length<=2?join(String(letters.length),lower):letters.length===3?join("3",part(0,1),lower):join(part(0,2),part(2,4),lower);};
const directories=(parent:string):string[]=>{try{return readdirSync(parent).map(name=>join(parent,name)).filter(path=>statSync(path).isDirectory());}catch{return[];}};
const isFile=(path:string):boolean=>{try{return statSync(path).isFile();}catch{return false;}};

/** 🕳️ The `name-version` of every locked package whose archive or whose index entry the Cargo home does not hold, in lock order. */
export function cargoRegistryMissingV1(home:string,locked:readonly(readonly[string,string])[]):string[]{
 const archives=directories(join(home,policy.registryCache)),indexes=directories(join(home,policy.registryIndex)).map(path=>join(path,".cache"));
 return locked.filter(([name,version])=>!archives.some(directory=>isFile(join(directory,name+"-"+version+policy.archiveSuffix)))||!indexes.some(directory=>isFile(join(directory,indexEntry(name))))).map(([name,version])=>name+"-"+version);
}

/** 🧾️ What one registry ensure is asked: the selected manifest, the Cargo home the offline Cargo reads and whether the network grant is absent. */
export type CargoRegistryRequestV1=Readonly<{manifest:string;home:string;language:CargoLockLanguageV1;offline:boolean}>;

/** 📥️ Makes the Cargo home hold every archive and index entry of the locked graph of the workspace owning the manifest, once per gap, under a per-home try-lease and with a report before and after `cargo fetch --locked`, which never writes the lockfile; answers how many packages were missing and are now held. Only the network grant refuses the fetch, never the `--offline` of the child that follows.
 * @see https://doc.rust-lang.org/cargo/commands/cargo-fetch.html */
export async function ensureCargoRegistryV1(request:CargoRegistryRequestV1,port:CargoLockPortV1):Promise<number>{
 const manifest=resolve(request.manifest),located=await port.run(["locate-project","--workspace","--message-format","plain","--manifest-path",manifest]),owner=located.status===0&&located.stdout.trim()?located.stdout.trim().split("\n")[0]!:manifest,workspace=dirname(owner);
 if(located.status===null)throw cargoLockRefusalV1(request.language,"interrupted",null,{workspace,detail:detail(located)},located);
 let content:string;try{content=readFileSync(join(workspace,"Cargo.lock"),"utf8");}catch{return 0;}
 const locked=cargoLockedArchivesV1(content),gap=cargoRegistryMissingV1(request.home,locked);
 const refuse=(key:keyof typeof messages,missing:readonly string[],run:CargoLockRunV1):CargoLockRefusedV1=>{
  const output=run.stderr+"\n"+run.stdout;
  return cargoLockRefusalV1(request.language,key,cargoLockMissingCrateV1(output)??missing[0]??null,{workspace,count:missing.length,crate:missing[0]??"",detail:detail(run)},run);
 };
 if(gap.length===0)return 0;
 if(request.offline&&!port.restoreRegistry)throw refuse("unfetchableOffline",gap,{status:null,stdout:"",stderr:""});
 const resource=policy.resourcePrefix+"registry:"+request.home,started=Date.now();let reported=started;
 for(;;){
  const hold=await port.tryHold(resource);
  if(hold){
   let fetched:CargoLockRunV1,missing:string[];
   try{
    const before=cargoRegistryMissingV1(request.home,locked);if(before.length===0)return 0;
    await port.restoreRegistry?.(content,request.home,request.offline);
    const rest=cargoRegistryMissingV1(request.home,locked);if(rest.length===0)return before.length;
    if(request.offline)throw refuse("unfetchableOffline",rest,{status:null,stdout:"",stderr:""});
    port.report(text("fetching",request.language,{workspace,count:rest.length,crate:rest[0]!}));
    fetched=await port.run(["fetch","--locked","--manifest-path",manifest]);missing=cargoRegistryMissingV1(request.home,locked);if(fetched.status!==null&&fetched.status===0&&missing.length===0){port.report(text("fetched",request.language,{workspace,count:locked.length}));return rest.length;}
    if(fetched.status===null)throw cargoLockRefusalV1(request.language,"interrupted",null,{workspace,detail:detail(fetched)},fetched);
    throw refuse("unfetchable",missing.length?missing:rest,fetched);
   }finally{hold.release();}
  }
  if(cargoRegistryMissingV1(request.home,locked).length===0)return 0;
  const now=Date.now();if(now-reported>=policy.waitingReportMilliseconds){reported=now;port.report(text("waitingRegistry",request.language,{workspace,seconds:Math.round((now-started)/1000)}));}
  await port.pause(policy.pollMilliseconds);
 }
}
