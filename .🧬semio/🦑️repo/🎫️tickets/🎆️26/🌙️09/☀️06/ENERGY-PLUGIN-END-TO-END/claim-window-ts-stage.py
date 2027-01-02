from pathlib import Path
import hashlib, sys
if "--apply" in sys.argv and any(flag in sys.argv for flag in ("--verify","--admission")): raise SystemExit("apply cannot be combined with checks")
root = Path.cwd()
base = root / "🧰️framework/🔨️modules/📁️filesystem/🏷️file-claims"
source, tests = base / "🟦️.ts", base / "🧪️tests/🟦️.ts"
pins = {source: "a2a8dd03b4ea4113474ba631fd5d3a8071f060813efd821357d6e5eebbb68bea", tests: "b331abb7b4fe13b94d38876139f11aa680cbaa0b7208f89fe46149e253daf5d5"}
old = {path: path.read_bytes() for path in pins}
for path, value in old.items(): assert hashlib.sha256(value).hexdigest() == pins[path], f"preimage changed: {path}"
s = old[source].decode()
before_valid = "Number.isInteger(row.atMs)"
assert s.count(before_valid)==1
s=s.replace(before_valid,"Number.isSafeInteger(row.atMs)&&(row.atMs as number)<=FILE_CLAIMS_POLICY_V1.maximumEventTimestamp")
writer = " const path=join(directory,`${String(event.atMs).padStart(13,\"0\")}-${event.agent}-${event.id}.json`);"
assert s.count(writer)==1
s=s.replace(writer," if(!Number.isSafeInteger(event.atMs)||event.atMs>FILE_CLAIMS_POLICY_V1.maximumEventTimestamp||event.atMs<0||typeof event.agent!==\"string\"||!validClaimAgentV1(event.agent)||typeof event.id!==\"string\"||!/^[0-9a-f]{8}$/u.test(event.id))return undefined;\n"+writer)
start = s.index("const eventFile=")
end = s.index("/** 📍️ The asynchronous form of `claimDirectoriesV1`", start)
replacement = r'''const eventFile=(name:string):boolean=>name.endsWith(".json")&&!name.startsWith(".");
type ClaimNameV1=Readonly<{at:bigint;agent:string;id:string}>;
const claimName=(name:string):ClaimNameV1|undefined=>{
 const match=/^([0-9]{13,20})-([A-Za-z0-9][A-Za-z0-9._-]{0,39})-([0-9a-f]{8})\.json$/u.exec(name);
 if(match===null||match[1]!.length>13&&match[1]!.startsWith("0"))return undefined;
 const at=BigInt(match[1]!);
 return at<=BigInt(FILE_CLAIMS_POLICY_V1.maximumEventTimestamp)?{at,agent:match[2]!,id:match[3]!}:undefined;
};
const stampOf=(name:string):number=>{const parts=claimName(name);return parts===undefined?Number.POSITIVE_INFINITY:Number(parts.at);};
type ClaimEventFileV1=Readonly<{name:string;path:string;parts:ClaimNameV1}>;
const byNewestFile=(left:ClaimEventFileV1,right:ClaimEventFileV1):number=>{
 const compare=(a:string,b:string)=>a<b?-1:a>b?1:0;
 return left.parts.at>right.parts.at?-1:left.parts.at<right.parts.at?1:compare(right.parts.id,left.parts.id)||compare(left.name,right.name)||compare(left.path,right.path);
};
const maximumWindow=(requested?:number):number=>requested!==undefined&&Number.isSafeInteger(requested)&&requested>=0?Math.min(requested,FILE_CLAIMS_POLICY_V1.maximumEvents):FILE_CLAIMS_POLICY_V1.maximumEvents;
const cutoffOf=(since:number):bigint|undefined=>since===Number.NEGATIVE_INFINITY?0n:Number.isFinite(since)?BigInt(Math.max(0,Math.ceil(since))):undefined;
export type ClaimReadStatusV1=Readonly<{damaged:number;malformedNames:number;truncated:number;unavailable:number;unlisted:number;fresh:boolean}>;
export type ClaimReadV1=ClaimReadStatusV1&Readonly<{events:readonly ClaimEventV1[]}>;
export type ClaimObservedStateV1=ClaimStateV1&Readonly<{read:ClaimReadStatusV1&Readonly<{offline:boolean}>}>;

/** 🧾️ Compares a journal body to its exact, safe-integer filename identity. */
function readEvent(text:string,parts:ClaimNameV1):ClaimEventV1|null{
 const value:unknown=JSON.parse(text);
 return valid(value)&&value.id===parts.id&&value.agent===parts.agent&&BigInt(value.atMs)===parts.at?value:null;
}

/** 📖️ Reads a bounded newest-first canonical filename window. Damage outside that body window is unknown when truncated. */
export function readClaimEventsV1(directories:readonly string[],sinceMs=0,maximumEvents?:number):ClaimReadV1{
 const events:ClaimEventV1[]=[],files:ClaimEventFileV1[]=[];
 let damaged=0,malformedNames=0,unavailable=0,unlisted=0;const cutoff=cutoffOf(sinceMs);
 for(const directory of new Set(directories)){
  let names:string[];
  try{names=readdirSync(directory);}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")unlisted++;continue;}
  for(const name of names){
   if(!eventFile(name))continue;
   const parts=claimName(name);if(parts===undefined){damaged++;malformedNames++;continue;}
   if(cutoff!==undefined&&parts.at>=cutoff)files.push({name,path:join(directory,name),parts});
  }
 }
 files.sort(byNewestFile);
 const maximum=maximumWindow(maximumEvents),truncated=Math.max(0,files.length-maximum);
 for(const {path,parts} of files.slice(0,maximum)){
  try{
   if(statSync(path).size>FILE_CLAIMS_POLICY_V1.maximumEventBytes){damaged++;continue;}
   const value=readEvent(readFileSync(path,"utf8"),parts);
   if(value===null)damaged++;else events.push(value);
  }catch(error){if(error instanceof SyntaxError)damaged++;else unavailable++;}
 }
 return Object.freeze({events:Object.freeze(events),damaged,malformedNames,truncated,unavailable,unlisted,fresh:damaged===malformedNames&&truncated===0&&unavailable===0&&unlisted===0});
}

/** 🧠️ Immutable source paths already checked; null marks a malformed selected body. */
export type ClaimEventMemoV1=Map<string,ClaimEventV1|null>;

/** 📖️ Reads the same bounded canonical window without blocking the event loop. */
export async function readClaimEventsAsyncV1(directories:readonly string[],options:Readonly<{signal?:AbortSignal;known?:ClaimEventMemoV1;concurrency?:number;sinceMs?:number;maximumEvents?:number}>={}):Promise<ClaimReadV1>{
 const events:ClaimEventV1[]=[],known=options.known,width=Math.max(1,options.concurrency??FILE_CLAIMS_POLICY_V1.readConcurrency),seen=new Set<string>();
 let damaged=0,malformedNames=0,unavailable=0,unlisted=0;const cutoff=cutoffOf(options.sinceMs??0);
 const files:ClaimEventFileV1[]=[];
 for(const directory of new Set(directories)){
  options.signal?.throwIfAborted();
  let names:string[];
  try{names=await readdir(directory);}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")unlisted++;continue;}
  for(const name of names){
   if(!eventFile(name))continue;
   const parts=claimName(name);if(parts===undefined){damaged++;malformedNames++;continue;}
   if(cutoff!==undefined&&parts.at>=cutoff)files.push({name,path:join(directory,name),parts});
  }
 }
 files.sort(byNewestFile);
 const maximum=maximumWindow(options.maximumEvents),truncated=Math.max(0,files.length-maximum),selected=files.slice(0,maximum);
 const load=async(file:ClaimEventFileV1):Promise<ClaimEventV1|null|undefined>=>{
  const held=known?.get(file.path);
  if(held===null)return null;
  if(held!==undefined&&valid(held)&&held.id===file.parts.id&&held.agent===file.parts.agent&&Number.isSafeInteger(held.atMs)&&BigInt(held.atMs)===file.parts.at)return held;
  try{
   if((await stat(file.path)).size>FILE_CLAIMS_POLICY_V1.maximumEventBytes){known?.set(file.path,null);return null;}
   const value=readEvent(await readFile(file.path,"utf8"),file.parts);
   known?.set(file.path,value);return value;
  }catch(error){if(error instanceof SyntaxError){known?.set(file.path,null);return null;}return undefined;}
 };
 for(let start=0;start<selected.length;start+=width){
  options.signal?.throwIfAborted();
  const batch=selected.slice(start,start+width);for(const file of batch)seen.add(file.path);
  for(const value of await Promise.all(batch.map(load))){if(value===undefined)unavailable++;else if(value===null)damaged++;else events.push(value);}
 }
 if(known!==undefined&&known.size>FILE_CLAIMS_POLICY_V1.maximumEvents*2)for(const path of known.keys())if(!seen.has(path))known.delete(path);
 return Object.freeze({events:Object.freeze(events),damaged,malformedNames,truncated,unavailable,unlisted,fresh:damaged===malformedNames&&truncated===0&&unavailable===0&&unlisted===0});
}

'''
s = s[:start] + replacement + s[end:]
before_list="export function listClaimsV1(directories:ClaimDirectoriesV1,nowMs:number=Date.now()):ClaimStateV1{return stateAt(directories.read,nowMs);}"
after_list="""export function listClaimsV1(directories:ClaimDirectoriesV1,nowMs:number=Date.now()):ClaimObservedStateV1{
 const read=readClaimEventsV1(directories.read,nowMs-FILE_CLAIMS_POLICY_V1.retentionMilliseconds);
 const {events,...status}=read;
 const offline=directories.skipped!==undefined;
 return Object.freeze({...foldClaimEventsV1(events,nowMs),read:Object.freeze({...status,offline,fresh:status.fresh&&!offline})});
}"""
assert s.count(before_list)==1
s=s.replace(before_list,after_list)
t = old[tests].decode()
t = t.replace("existsSync,mkdirSync,", "existsSync,readFileSync,mkdirSync,")
t = t.replace("readClaimEventsV1,releaseClaimsV1", "readClaimEventsV1,readClaimEventsAsyncV1,releaseClaimsV1")
t += r"""
test("canonical windows share bounded selection and exact malformed accounting",async()=>{
 const rows=JSON.parse(readFileSync(new URL("./🧫️fixtures/window.json",import.meta.url),"utf8")) as any[];
 for(const row of rows){
  const root=scratch();
  try{
   for(const file of row.files){
    let body:string;
    if(file.kind==="malformed")body="{";
    else if(file.kind==="oversize")body="x".repeat(policy.maximumEventBytes+1);
    else{
     const match=/^([0-9]+)-(.+)-([0-9a-f]{8})\.json$/u.exec(file.name)!;
     body=JSON.stringify({version:1,id:file.kind==="mismatch"?"ffffffff":match[3],kind:file.kind==="release"?"released":"claimed",agent:match[2],path:"src/a",atMs:Number(match[1])});
    }
    writeFileSync(join(root,file.name),body);
   }
   const sync=readClaimEventsV1([root],row.now-policy.retentionMilliseconds,row.maximum);
   const asyncRead=await readClaimEventsAsyncV1([root],{sinceMs:row.now-policy.retentionMilliseconds,maximumEvents:row.maximum,concurrency:2});
   for(const result of [sync,asyncRead]){
    expect(result.events.map(event=>event.id)).toEqual(row.expected.ids);
    expect([result.damaged,result.truncated,result.unavailable,result.unlisted]).toEqual([row.expected.damaged,row.expected.truncated,0,0]);
   }
  }finally{rmSync(root,{recursive:true,force:true});}
 }
});
"""
t += r"""
test("new releases displace old cached entries and safe timestamps do not alias",async()=>{
 const root=scratch(),known=new Map();
 try{
  const add=(id:string,kind:"claimed"|"released",atMs:number)=>appendClaimEventV1(root,{version:1,id,kind,agent:"peer-agent",path:"src/a",atMs});
  add("00000001","claimed",NOW-300);add("00000002","claimed",NOW-200);
  await readClaimEventsAsyncV1([root],{known,maximumEvents:2});
  add("00000003","released",NOW-100);
  const latest=await readClaimEventsAsyncV1([root],{known,maximumEvents:2});
  expect(latest.events.map(event=>event.id)).toEqual(["00000003","00000002"]);expect(latest.truncated).toBe(1);
  expect(add("00000004","claimed",Number.MAX_SAFE_INTEGER+1)).toBeUndefined();
  expect(appendClaimEventV1(root,{version:1,id:"invalid",kind:"claimed",agent:"peer-agent",path:"src/a",atMs:NOW})).toBeUndefined();
  writeFileSync(join(root,`${String(NOW).padStart(13,"0")}-peer-agent-00000005.json`),"{");
  const observed=listClaimsV1({write:root,read:[root]},NOW);expect(observed.read.damaged).toBe(1);expect(observed.read.fresh).toBe(false);
  const unreadable=join(root,"not-a-directory");writeFileSync(unreadable,"x");const incomplete=listClaimsV1({write:root,read:[unreadable]},NOW);expect(incomplete.read.unlisted).toBe(1);expect(incomplete.read.fresh).toBe(false);
  const wide=join(root,"wide");mkdirSync(wide);
  const body=(id:string)=>`{"version":1,"id":"${id}","kind":"claimed","agent":"a","path":"src/a","atMs":9007199254740991}`;
  writeFileSync(join(wide,"9007199254740991-a-00000001.json"),body("00000001"));
  writeFileSync(join(wide,"9007199254740990-a-00000002.json"),body("00000002"));
  writeFileSync(join(wide,"9007199254740992-a-00000003.json"),body("00000003"));
  for(const result of [readClaimEventsV1([wide],0,2),await readClaimEventsAsyncV1([wide],{maximumEvents:2})]){
   expect(result.events.map(event=>event.id)).toEqual(["00000001"]);expect([result.damaged,result.malformedNames,result.fresh]).toEqual([2,1,false]);
  }
 }finally{rmSync(root,{recursive:true,force:true});}
});
"""
updates = {source: s.encode(), tests: t.encode()}
for path, value in updates.items(): print(hashlib.sha256(value).hexdigest(), len(value), path.relative_to(root))
if "--apply" in sys.argv:
    for path in old: assert path.read_bytes() == old[path], f"concurrent change: {path}"
    for path, value in updates.items(): path.write_bytes(value)

if "--verify" in sys.argv:
    assert "--apply" not in sys.argv
    import json, runpy, subprocess
    schema_stage = runpy.run_path(str(root / ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END/claim-window-schema-stage.py"))
    staged_schema = schema_stage["updates"][schema_stage["schema"]].decode()
    verify = root / ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END/claim-window-ts-verify.ts"
    result = subprocess.run(["repo","tools","exec","--light","bun","--",str(verify)], input=json.dumps([updates[source].decode(),updates[tests].decode(),staged_schema]).encode(), check=False)
    if result.returncode: raise SystemExit(result.returncode)
