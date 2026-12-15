"""WRV: mesh gate verb `sync-on` (removes the pause switch `.cache/f/sync.json`) and `status` facts `lost` (counts, bytes, sample paths of `.cache/f/lost/`). Idempotent; every anchor asserted."""
import json,os
M="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh"
P=lambda *a:os.path.join(M,*a)
texts={}
def current(path):
    if path not in texts: texts[path]=open(path,encoding="utf-8").read()
    return texts[path]
def edit(path,old,new,marker=None):
    s=current(path)
    if (marker or new) in s: return
    assert s.count(old)==1,(path,old[:70],s.count(old))
    texts[path]=s.replace(old,new,1)
S=P("🧬️schema","🔣️.json")
edit(S,'    "rebaseline",\n    "adopt",','    "rebaseline",\n    "sync-on",\n    "adopt",','"sync-on",\n    "adopt"')
edit(S,'     "rebaseline": {\n      "enabled": true,\n      "arguments": "cancel-word"\n     },\n','     "rebaseline": {\n      "enabled": true,\n      "arguments": "cancel-word"\n     },\n     "sync-on": {\n      "enabled": true,\n      "arguments": "none"\n     },\n','"sync-on": {')
edit(S,'    "rebaseline": {\n     "file": ".cache/f/boot/rebaseline.json",','    "sync": {\n     "file": ".cache/f/sync.json"\n    },\n    "lost": {\n     "directory": ".cache/f/lost",\n     "maximumEntries": 5000,\n     "samples": 20\n    },\n    "rebaseline": {\n     "file": ".cache/f/boot/rebaseline.json",','"lost": {\n     "directory"')
edit(S,'      "resync",\n      "sync"\n     ],','      "resync",\n      "sync",\n      "lost"\n     ],','"sync",\n      "lost"')
edit(S,'      "resync": {\n       "type": "object",\n       "additionalProperties": false,\n       "required": [\n        "rebaseline",','''      "lost": {
       "description": "EN: What a rebaseline kept of this machine under `.cache/f/lost/` (the differing files the mesh head replaced): the number of rounds (`<hlc>` directories), files and bytes, at most `samples` paths with their size, `truncated` when more than `maximumEntries` entries were walked; null without the directory. DE: Was eine Neubasierung unter `.cache/f/lost/` aufbewahrt hat: Runden, Dateien, Bytes und höchstens `samples` Pfade mit Größe.",
       "type": [
        "object",
        "null"
       ],
       "additionalProperties": false,
       "required": [
        "rounds",
        "files",
        "bytes",
        "truncated",
        "sample"
       ],
       "properties": {
        "rounds": {"type": "integer", "minimum": 0},
        "files": {"type": "integer", "minimum": 0},
        "bytes": {"type": "integer", "minimum": 0},
        "truncated": {"type": "boolean"},
        "sample": {
         "type": "array",
         "maxItems": 20,
         "items": {
          "type": "object",
          "additionalProperties": false,
          "required": ["path", "bytes"],
          "properties": {"path": {"type": "string", "maxLength": 240}, "bytes": {"type": "integer", "minimum": 0}}
         }
        }
       }
      },
      "resync": {
       "type": "object",
       "additionalProperties": false,
       "required": [
        "rebaseline",''','"lost": {\n       "description": "EN: What a rebaseline kept')
J=P("🟨️.mjs")
edit(J,"  sync:sync===undefined?null:{enabled:typeof sync.enabled===\"boolean\"?sync.enabled:null,ageMs:file(\"sync.json\")?.ageMs??null}\n","  sync:sync===undefined?null:{enabled:typeof sync.enabled===\"boolean\"?sync.enabled:null,ageMs:file(\"sync.json\")?.ageMs??null},\n  lost:meshLostFactsV1(worktree)\n","  lost:meshLostFactsV1(worktree)")
edit(J,"/** 🩻️ What the files of the worktree (`.cache/f`) say about the daemon child","""/** 🗄️ What a rebaseline kept of this worktree under `.cache/f/lost/<hlc>/...` (`Policy.lost`): rounds, files, bytes and the first `samples` paths with their size, walked breadth first and bounded by `maximumEntries`; `null` without the directory.
 * @see ./🧬️schema/🔣️.json `DaemonFacts.lost` */
export function meshLostFactsV1(worktree,policy=meshPolicyV1.lost){
 if(typeof worktree!=="string")return null;
 const root=join(worktree,...policy.directory.split("/"));let rounds;
 try{rounds=readdirSync(root,{withFileTypes:true}).filter(entry=>entry.isDirectory());}catch{return null;}
 const sample=[];let files=0,bytes=0,seen=0,truncated=false;
 const queue=rounds.map(entry=>[join(root,entry.name),entry.name]);
 while(queue.length>0&&!truncated){
  const [directory,relative]=queue.shift();let entries;
  try{entries=readdirSync(directory,{withFileTypes:true});}catch{continue;}
  for(const entry of entries){
   if(++seen>policy.maximumEntries){truncated=true;break;}
   const path=join(directory,entry.name),shown=`${relative}/${entry.name}`;
   if(entry.isDirectory()){queue.push([path,shown]);continue;}
   let size=0;try{size=lstatSync(path).size;}catch{}
   files++;bytes+=size;if(sample.length<policy.samples)sample.push({path:shown.slice(0,240),bytes:size});
  }
 }
 return {rounds:rounds.length,files,bytes,truncated,sample};
}

/** 🔌️ Turns the replica of this worktree on again (`sync-on`): removes the pause switch `.cache/f/sync.json` (`Policy.sync`), which the running daemon notices on its next pass; answers whether it was paused.
 * @see ../../🟦️.ts `setSyncEnabledV1` */
export function meshSyncOnV1(platform=meshPlatformV1()){
 const worktree=entryManifest(platform)?.worktree;
 if(typeof worktree!=="string")throw Error("no worktree / kein Arbeitsbaum");
 const file=join(worktree,...meshPolicyV1.sync.file.split("/")),switchFile=readJson(file);
 if(switchFile===undefined)return {was:"on"};
 rmSync(file,{force:true});
 return {was:switchFile.enabled===false?"off":"on"};
}

/** 🩻️ What the files of the worktree (`.cache/f`) say about the daemon child""","export function meshLostFactsV1")
edit(J,'verdict.verb==="rebaseline"?meshRebaselineV1(args.length===1,platform):','verdict.verb==="rebaseline"?meshRebaselineV1(args.length===1,platform):verdict.verb==="sync-on"?meshSyncOnV1(platform):','verdict.verb==="sync-on"?meshSyncOnV1')
D=P("🟨️.d.mts")
edit(D,'/** 🧭️ The bytes of the rebaseline marker. */','/** 🗄️ What a rebaseline kept under `.cache/f/lost/`. */\nexport function meshLostFactsV1(worktree: string, policy?: MeshRowV1): MeshRowV1 | null;\n/** 🔌️ Removes the pause switch of the replica of this worktree. */\nexport function meshSyncOnV1(platform?: MeshPlatformV1): MeshRowV1;\n/** 🧭️ The bytes of the rebaseline marker. */','export function meshSyncOnV1')
F=P("🧪️tests","🧫️fixtures","🔣️.json")
d=json.loads(current(F))
if not any(c["command"]=="sync-on" for c in d["gate"]):
    for cmd,exp in [("sync-on",{"ok":True,"verb":"sync-on","args":[]}),("sync-on now",{"ok":False,"verb":"sync-on","reason":"argument-invalid"})]: d["gate"].append({"command":cmd,"expected":exp})
    texts[F]=json.dumps(d,indent=1,ensure_ascii=False)+"\n"
T=P("🧪️tests","🟦️.ts")
edit(T,'import {meshRebaselineV1,','import {meshLostFactsV1,meshSyncOnV1,meshRebaselineV1,','import {meshLostFactsV1,')
BEH='''
test("lost lists what a rebaseline kept (rounds, files, bytes, bounded sample) and is null without the directory; sync-on removes only a pause switch",()=>{
 const worktree=temporary(),entry=temporary(),previous=process.env["SEMIO_FLEET_ENTRY_DIR"];
 writeFileSync(join(entry,"entry.json"),JSON.stringify({version:1,worktree}));process.env["SEMIO_FLEET_ENTRY_DIR"]=entry;
 try{
  expect(meshLostFactsV1(worktree)).toBeNull();
  const lost=join(worktree,".cache","f","lost");
  mkdirSync(join(lost,"h1","a","b"),{recursive:true});mkdirSync(join(lost,"h2"),{recursive:true});
  writeFileSync(join(lost,"h1","a","b","x.ts"),"12345");writeFileSync(join(lost,"h1","y.ts"),"123");writeFileSync(join(lost,"h2","z.ts"),"1");
  const facts=meshLostFactsV1(worktree) as {rounds:number;files:number;bytes:number;truncated:boolean;sample:{path:string;bytes:number}[]};
  expect({rounds:facts.rounds,files:facts.files,bytes:facts.bytes,truncated:facts.truncated}).toEqual({rounds:2,files:3,bytes:9,truncated:false});
  expect(facts.sample.map(row=>row.path).sort()).toEqual(["h1/a/b/x.ts","h1/y.ts","h2/z.ts"]);
  expect(meshLostFactsV1(worktree,{directory:".cache/f/lost",maximumEntries:2,samples:1})).toMatchObject({truncated:true,sample:[{}]});
  const file=join(worktree,".cache","f","sync.json");
  expect(meshSyncOnV1("linux")).toEqual({was:"on"});
  writeFileSync(file,JSON.stringify({version:1,enabled:false}));
  expect(meshSyncOnV1("linux")).toEqual({was:"off"});expect(existsSync(file)).toBe(false);
 }finally{if(previous===undefined)delete process.env["SEMIO_FLEET_ENTRY_DIR"];else process.env["SEMIO_FLEET_ENTRY_DIR"]=previous;}
});
'''
tt=current(T)
if "lost lists what a rebaseline kept" not in tt: texts[T]=tt.rstrip("\n")+"\n"+BEH
changed=[p for p,t in texts.items() if open(p,encoding="utf-8").read()!=t]
for p in changed: open(p,"w",encoding="utf-8").write(texts[p])
print("changed",len(changed),"files")
