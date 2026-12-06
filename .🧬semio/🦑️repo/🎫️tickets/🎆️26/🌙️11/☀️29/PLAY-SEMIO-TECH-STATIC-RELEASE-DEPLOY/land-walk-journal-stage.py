#!/usr/bin/env python3
import importlib.util, json, shutil, subprocess, sys, tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[6]
STAGE = HERE / "🗑️generated" / "j"

spec = importlib.util.spec_from_file_location("land_walk_stage", HERE / "land-walk-stage.py")
k = importlib.util.module_from_spec(spec)
spec.loader.exec_module(k)

LAND = k.LAND
OVERLAY = k.OVERLAY
RUN = k.RUN
SYNC = k.SYNC
SYNC_SCHEMA = k.SYNC_SCHEMA
LAND_SCHEMA = k.LAND_SCHEMA
FLOW = LAND + "🧭️flow/🟦️.ts"
COMMAND = LAND + "⌨️command/🟦️.ts"
LAND_TEXTS = LAND + "📖️texts/🔣️.json"
STAGE_TEXTS = LAND + "🎭️stage-run/📖️texts/🟦️.ts"
REFRESH = LAND + "🪟️overlay/🔄️refresh/"
MODULE = REFRESH + "🟦️.ts"
SCHEMA = REFRESH + "🧬️schema/🔣️.json"
TEST = REFRESH + "🧪️tests/🟦️.ts"
SCENARIOS = REFRESH + "🧪️tests/🔣️refresh-scenarios.json"
MODEL = REFRESH + "🧪️tests/🐍️refresh-model.py"
NEW = [MODULE, SCHEMA, TEST, SCENARIOS, MODEL]
EXISTING = [OVERLAY, RUN, SYNC, SYNC_SCHEMA, LAND_SCHEMA, FLOW, COMMAND, LAND_TEXTS, STAGE_TEXTS]
CHECKOUT = EXISTING + NEW


def sub(text, old, new):
    assert text.count(old) == 1, (text.count(old), old[:100])
    return text.replace(old, new)


def dump(value):
    return json.dumps(value, indent=2, ensure_ascii=False) + "\n"


def landed(read):
    return "export function stageKeepSyncManifestV1" in read(SYNC)


def base(read):
    if landed(read):
        return read
    out = k.build(read)
    return lambda rel: out[rel] if rel in out else read(rel)


SCENARIO_LIST = [
    {
        "name": "write add delete",
        "base": {"lib/a.ts": "1\n", "lib/b/c.ts": "2\n", "lib/d.ts": "3\n"},
        "excludedNames": [], "staged": [], "interruptAfter": None, "gate": [],
        "ops": [
            {"op": "write", "path": "lib/a.ts", "content": "10\n"},
            {"op": "write", "path": "lib/b/new.ts", "content": "n\n"},
            {"op": "delete", "path": "lib/d.ts"},
        ],
    },
    {
        "name": "rename file and folder, remove a subfolder",
        "base": {"lib/a.ts": "a\n", "lib/x/y.ts": "y\n", "lib/x/z/w.ts": "w\n", "lib/keep.ts": "k\n"},
        "excludedNames": [], "staged": [], "interruptAfter": None, "gate": [],
        "ops": [
            {"op": "rename", "from": "lib/a.ts", "to": "lib/b.ts"},
            {"op": "renamedir", "from": "lib/x", "to": "lib/q"},
            {"op": "rmdir", "path": "lib/q/z"},
        ],
    },
    {
        "name": "folders the journal never reports",
        "base": {"lib/keep.ts": "k\n", "lib/node_modules/m.js": "m\n", "lib/node_modules/n/o.js": "o\n", "lib/gone/node_modules/g.js": "g\n"},
        "excludedNames": ["node_modules"], "staged": [], "interruptAfter": None, "gate": [],
        "ops": [
            {"op": "write", "path": "lib/node_modules/m.js", "content": "m2\n"},
            {"op": "delete", "path": "lib/node_modules/n/o.js"},
            {"op": "write", "path": "lib/p/node_modules/new.js", "content": "new\n"},
            {"op": "write", "path": "lib/keep.ts", "content": "k2\n"},
            {"op": "rmdir", "path": "lib/gone"},
        ],
    },
    {
        "name": "staged files of the last landing are reverted",
        "base": {"lib/a.ts": "a\n", "lib/b.ts": "b\n"},
        "excludedNames": [], "staged": ["lib/a.ts", "lib/new.ts"], "interruptAfter": None, "gate": [],
        "ops": [{"op": "write", "path": "lib/b.ts", "content": "b2\n"}],
    },
    {
        "name": "interruption inside the rows",
        "base": {"lib/a.ts": "a\n", "lib/b.ts": "b\n", "lib/c.ts": "c\n", "lib/d.ts": "d\n"},
        "excludedNames": [], "staged": ["lib/a.ts"], "interruptAfter": 3, "gate": [],
        "ops": [
            {"op": "write", "path": "lib/a.ts", "content": "a2\n"},
            {"op": "write", "path": "lib/b.ts", "content": "b2\n"},
            {"op": "delete", "path": "lib/c.ts"},
            {"op": "write", "path": "lib/e.ts", "content": "e\n"},
            {"op": "write", "path": "lib/d.ts", "content": "d2\n"},
        ],
    },
    {
        "name": "interruption inside a folder rename",
        "base": {"lib/x/a.ts": "a\n", "lib/x/b.ts": "b\n", "lib/y.ts": "y\n"},
        "excludedNames": ["node_modules"], "staged": [], "interruptAfter": 2, "gate": [],
        "ops": [
            {"op": "renamedir", "from": "lib/x", "to": "lib/z"},
            {"op": "write", "path": "lib/z/node_modules/dep.js", "content": "dep\n"},
            {"op": "write", "path": "lib/y.ts", "content": "y2\n"},
        ],
    },
    {
        "name": "a gate writes, replaces and deletes files in the overlay",
        "base": {"lib/a.ts": "a\n", "lib/b/c.ts": "c\n", "lib/d.ts": "d\n", "lib/keep.ts": "k\n"},
        "excludedNames": [], "staged": [], "interruptAfter": None,
        "gate": [
            {"path": "lib/b/c.ts", "content": "GATE\n"},
            {"path": "lib/gen/sub/out.js", "content": "out\n"},
            {"path": "lib/d.ts", "content": None},
        ],
        "ops": [{"op": "write", "path": "lib/a.ts", "content": "a2\n"}],
    },
    {
        "name": "a gate writes into an unreported folder and the refresh is interrupted",
        "base": {"lib/a.ts": "a\n", "lib/node_modules/m.js": "m\n", "lib/keep.ts": "k\n"},
        "excludedNames": ["node_modules"], "staged": ["lib/a.ts"], "interruptAfter": 2,
        "gate": [
            {"path": "lib/node_modules/m.js", "content": "GATE\n"},
            {"path": "lib/tsbuild.info", "content": "cache\n"},
        ],
        "ops": [{"op": "write", "path": "lib/keep.ts", "content": "k2\n"}],
    },
]

MODEL_TEXT = '''import json,sys

def hidden(path,names):
    return any(part in names for part in path.split("/"))

def under(path,prefix):
    return path==prefix or path.startswith(prefix+"/")

def play(base,ops,names):
    live=dict(base)
    rows=[]
    for op in ops:
        kind=op["op"]
        if kind=="write":
            rows.append(["m" if op["path"] in live else "a",0,op["path"]])
            live[op["path"]]=op["content"]
        elif kind=="delete":
            rows.append(["r",0,op["path"]])
            live.pop(op["path"])
        elif kind=="rename":
            rows+=[["n",0,op["from"]],["n",0,op["to"]]]
            live[op["to"]]=live.pop(op["from"])
        elif kind=="rmdir":
            rows.append(["r",1,op["path"]])
            for path in [path for path in live if under(path,op["path"])]:
                live.pop(path)
        elif kind=="renamedir":
            rows+=[["n",1,op["from"]],["n",1,op["to"]]]
            for path in [path for path in live if under(path,op["from"])]:
                live[op["to"]+path[len(op["from"]):]]=live.pop(path)
    return live,[row for row in rows if not hidden(row[2],names)]

def judge(live,overlay,row):
    kind,directory,path=row
    if directory:
        for held in [held for held in overlay if under(held,path)]:
            if held not in live:
                overlay.pop(held)
        for present in live:
            if under(present,path):
                overlay[present]=live[present]
    elif path in live:
        overlay[path]=live[path]
    else:
        overlay.pop(path,None)

def members(live,overlay,path):
    prefix=path+"/"
    def kids(files):
        return {item[len(prefix):].split("/")[0] for item in files if item.startswith(prefix)}
    for kid in sorted(kids(overlay)|kids(live)):
        child=prefix+kid
        if child in live:
            overlay[child]=live[child]
        elif child in overlay:
            overlay.pop(child)
        else:
            held=any(under(item,child) for item in overlay)
            present=any(under(item,child) for item in live)
            if present and not held:
                judge(live,overlay,["m",1,child])
            elif held and not present:
                judge(live,overlay,["r",1,child])

def refresh(live,overlay,rows,staged,previous,names,dirty,limit=None):
    work=rows+[["m",0,path] for path in staged]+[["m",1 if folder else 0,path] for folder,path in dirty]
    for index,row in enumerate(work):
        if limit is not None and index>=limit:
            return False
        if index>=len(rows)+len(staged) and row[1]==1:
            members(live,overlay,row[2])
        else:
            judge(live,overlay,row)
    found=sorted(path for path in live if hidden(path,names))
    for path in previous:
        if path not in live:
            overlay.pop(path,None)
    for path in found:
        overlay[path]=live[path]
    return True

def run(case):
    names=case["excludedNames"]
    live,rows=play(case["base"],case["ops"],names)
    previous=sorted(path for path in case["base"] if hidden(path,names))
    dirty=set()
    for write in case["gate"]:
        parts=write["path"].split("/")
        dirty.add((False,write["path"]))
        for size in range(2,len(parts)):
            dirty.add((True,"/".join(parts[:size])))
    dirty=sorted(dirty,key=lambda item:item[1])
    def stale():
        overlay=dict(case["base"])
        for path in case["staged"]:
            overlay[path]="STAGED\\n"
        for write in case["gate"]:
            if write["content"] is None:
                overlay.pop(write["path"],None)
            else:
                overlay[write["path"]]=write["content"]
        return overlay
    overlay=stale()
    refresh(live,overlay,rows,case["staged"],previous,names,dirty)
    cut=case["interruptAfter"]
    resumed=stale()
    if cut is not None:
        refresh(live,resumed,rows,case["staged"],previous,names,dirty,cut)
    refresh(live,resumed,rows,case["staged"],previous,names,dirty)
    return {"name":case["name"],"rows":rows,"live":live,"overlay":overlay,"resumed":resumed,"agree":overlay==live and resumed==live}

with open(sys.argv[1],encoding="utf-8") as handle:
    cases=json.load(handle)["scenarios"]
print(json.dumps([run(case) for case in cases]))
'''

SCHEMA_VALUE = {
    "$schema": "http://json-schema.org/draft-07/schema#",
    "title": "Land overlay refresh policy (v1)",
    "$comment": "EN: A warm land overlay is brought up to date from the change journal of the checkout instead of a walk of the live tree: the rows since the last complete sync, the paths the last landing staged, and the folders and files the journal never reports (its excluded names), which are found by listing the folders of the cloned roots. The result equals the walk; a journal that cannot vouch, a cold overlay or an aged record leads to the walk. `progressEveryFolders` is the number of folders after which a long walk reports its progress. The gates run arbitrary code (tests, cargo) in the overlay, so what they write cannot be declared: after the gates the land lists the overlay once (readdir and lstat, no live read) and records every path whose change time is not before the start of the gates (less `gateSlackMilliseconds`) as `dirty`, which the next refresh re-judges against the live tree; a manifest is `open` from the sync until that listing is recorded, so a run that dies in the gates leaves a manifest the next run does not trust, and more than `maximumDirtyPaths` leaves none. DE: Ein warmes Land-Overlay wird aus dem Änderungsjournal des Checkouts statt aus einem Lauf über den Live-Baum aufgefrischt: die Zeilen seit dem letzten vollständigen Abgleich, die Pfade, die die letzte Landung vorbereitet hat, und die Ordner und Dateien, die das Journal nie meldet (seine ausgeschlossenen Namen), die durch das Auflisten der Ordner der geklonten Wurzeln gefunden werden. Das Ergebnis gleicht dem Lauf; ein Journal, das nicht bürgen kann, ein kaltes Overlay oder ein gealterter Eintrag führen zum Lauf. `progressEveryFolders` ist die Zahl der Ordner, nach der ein langer Lauf seinen Fortschritt meldet. Die Prüfschritte führen beliebigen Code (Tests, Cargo) im Overlay aus, daher lässt sich nicht deklarieren, was sie schreiben: nach den Prüfschritten listet die Landung das Overlay einmal (readdir und lstat, ohne den Live-Baum zu lesen) und vermerkt jeden Pfad, dessen Änderungszeit nicht vor dem Beginn der Prüfschritte liegt (abzüglich `gateSlackMilliseconds`), als `dirty`, was der nächste Abgleich gegen den Live-Baum neu beurteilt; ein Manifest ist ab dem Abgleich bis zur Aufnahme dieser Liste `open`, ein Lauf, der in den Prüfschritten stirbt, hinterlässt also ein Manifest, dem der nächste Lauf nicht traut, und mehr als `maximumDirtyPaths` hinterlässt keines.",
    "definitions": {
        "Policy": {
            "type": "object",
            "additionalProperties": False,
            "required": ["version", "progressEveryFolders", "gateSlackMilliseconds", "maximumDirtyPaths"],
            "properties": {"version": {"const": 1}, "progressEveryFolders": {"type": "integer", "minimum": 1}, "gateSlackMilliseconds": {"type": "integer", "minimum": 0}, "maximumDirtyPaths": {"type": "integer", "minimum": 1}},
            "const": {"version": 1, "progressEveryFolders": 1000, "gateSlackMilliseconds": 2000, "maximumDirtyPaths": 20000},
        }
    },
}

MODULE_TEXT = '''import {existsSync,lstatSync,readdirSync,rmSync,type Dirent} from "node:fs";
import {basename,join} from "node:path";
import {STAGE_SYNC_POLICY_V1,readStageSyncManifestV1,stageKeepSyncManifestV1,stagePlanSyncV1,stageSyncRowsV1,stageSyncTreeV1,writeStageSyncManifestV1,type StageSyncJournalV1} from "../../🎭️stage-run/🔁️change-sync/🟦️.ts";
import {landBuildOverlayV1,landOverlayMarkerV1,landUpdateTreeV1,type LandOverlayPortsV1} from "../🟦️.ts";
import {refuseLandV1,type LandTextKeyV1} from "../../📖️texts/🟦️.ts";
import type {LandChangesetV1,LandPolicyV1} from "../../🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🏷️ The declared policy of the overlay refresh (`./🧬️schema/🔣️.json`). */
export const LAND_REFRESH_POLICY_V1=Object.freeze({...schema.definitions.Policy.const});
/** 🔌️ The seams of a refresh: the change journal (`null`: none, the overlay is walked), the clock, the texts and the cancellation. */
export type LandRefreshPortsV1=Readonly<{journal:StageSyncJournalV1|null;now:()=>number;render:(code:string,detail?:string)=>string;text:(key:LandTextKeyV1,values?:Record<string,string|number>)=>string;notice:(line:string)=>void;signal?:AbortSignal}>;
/** 🔄️ One prepared refresh: the `update` and `synced` ports of the overlay build and the `finish` that records the sync. */
export type LandRefreshV1=Readonly<{update:(source:string,target:string,signal?:AbortSignal)=>Promise<void>;synced:(name:string)=>void;finish:(seconds:number)=>void}>;

const never=():boolean=>false;
const pending=(overlay:string):string=>overlay+STAGE_SYNC_POLICY_V1.manifestSuffix;
const cancelled=():Error=>refuseLandV1("cancelled","cancelled");
const gone=(path:string):boolean=>lstatSync(path,{throwIfNoEntry:false})===undefined;
const under=(path:string,top:string):boolean=>path.startsWith(top+"/");

/** 🔎️ Lists the files and folders below `top` that the journal never reports (`excluded`), by reading the folders only (no stat of a file) and not entering an excluded folder; the paths are relative to the checkout and sorted. */
export function landExcludedPathsV1(root:string,top:string,excluded:(path:string)=>boolean,fail:()=>Error,signal?:AbortSignal):readonly string[]{
 const found:string[]=[],stack=[top];
 while(stack.length>0){
  if(signal?.aborted)throw fail();
  const folder=stack.pop()!;
  let entries:Dirent[];
  try{entries=readdirSync(join(root,folder),{withFileTypes:true});}catch{continue;}
  for(const entry of entries){
   const child=folder+"/"+entry.name;
   if(excluded(child))found.push(child);else if(entry.isDirectory())stack.push(child);
  }
 }
 return found.sort();
}

/** 🧭️ Plans the refresh of a warm land overlay and keeps its record: the rows of the change journal since the last complete sync, replayed by `stageSyncRowsV1`, plus the staged paths of the last landing and the folders the journal never reports; a top folder the record does not vouch for, or any run the journal cannot vouch for, is walked (`landUpdateTreeV1`, with progress and cancellation). A run that dies keeps the record of the last complete sync (`stageKeepSyncManifestV1`), so the next run replays instead of walking. */
export async function landPrepareRefreshV1(input:Readonly<{root:string;overlay:string;staged:readonly string[];warm:boolean}>,ports:LandRefreshPortsV1):Promise<LandRefreshV1>{
 const {root,overlay}=input,manifest=pending(overlay),recorded=readStageSyncManifestV1(manifest),held=recorded?.open===true?undefined:recorded,quiet=ports.journal===null,excluder=ports.journal?.excluder()??never;
 if(recorded!==undefined&&held===undefined)writeStageSyncManifestV1(manifest,undefined);
 const plan=await stagePlanSyncV1({manifest,journal:ports.journal,warm:input.warm,resync:false,names:[],walked:[],now:ports.now,render:ports.render,...ports.signal?{signal:ports.signal}:{}});
 const current=new Set<string>(),scanned=new Set<string>(),handled=new Set<string>(),previous=new Set(held?.excluded??[]),kept=stageKeepSyncManifestV1(held,plan,input.staged);
 let roots:readonly string[]|undefined;
 const retain=():void=>{if(kept!==undefined&&roots!==undefined)writeStageSyncManifestV1(manifest,{...kept,roots,excluded:[...new Set([...previous,...current])].sort()});};
 writeStageSyncManifestV1(manifest,kept);
 if(!quiet)ports.notice(plan.mode==="journal"?ports.text("progress.refresh.journal",{rows:plan.rows.length}):ports.text("progress.refresh.full",{reason:plan.reason}));
 const scan=(name:string,signal?:AbortSignal):readonly string[]=>{
  if(ports.journal===null||scanned.has(name))return [];
  scanned.add(name);
  const found=landExcludedPathsV1(root,name,excluder,cancelled,signal??ports.signal);
  for(const path of found)current.add(path);
  return found;
 };
 const walk=async(source:string,target:string,signal:AbortSignal|undefined,name:string):Promise<void>=>{
  let folders=0;
  await landUpdateTreeV1(source,target,signal,()=>{folders++;if(!quiet&&folders%LAND_REFRESH_POLICY_V1.progressEveryFolders===0)ports.notice(ports.text("progress.refresh.walk",{count:folders,folder:name}));});
 };
 const update=async(source:string,target:string,signal?:AbortSignal):Promise<void>=>{
  const name=basename(source);
  if(roots===undefined){roots=plan.mode==="journal"&&held!==undefined?held.roots.filter(entry=>existsSync(join(overlay,entry))):[];retain();}
  if(plan.mode==="journal"&&roots.includes(name)&&lstatSync(target,{throwIfNoEntry:false})?.isDirectory()===true){
   const found=scan(name,signal);
   retain();
   const dirty=(held?.dirty??[]).map(path=>["m",lstatSync(join(overlay,path),{throwIfNoEntry:false})?.isDirectory()===true?1:0,path] as const);
   stageSyncRowsV1(root,overlay,name,[...plan.rows,...dirty],never,cancelled,signal);
   for(const path of found){
    if(lstatSync(join(root,path),{throwIfNoEntry:false})?.isDirectory()===true)stageSyncTreeV1(join(root,path),join(overlay,path),path,never,cancelled,signal);
    else stageSyncRowsV1(root,overlay,name,[["m",0,path] as const],never,cancelled,signal);
   }
   for(const path of previous)if(under(path,name)&&!found.includes(path)&&gone(join(root,path)))rmSync(join(overlay,path),{recursive:true,force:true});
   return;
  }
  await walk(source,target,signal,name);
 };
 const synced=(name:string):void=>{scan(name);handled.add(name);};
 const finish=(seconds:number):void=>{
  writeStageSyncManifestV1(manifest,plan.cursor===undefined?undefined:{version:1,epoch:plan.cursor.epoch,seq:plan.cursor.seq,at:ports.now(),roots:[...handled].sort(),staged:input.staged,excluded:[...current].sort(),open:true});
  if(!quiet)ports.notice(ports.text("progress.refresh.done",{seconds}));
 };
 return Object.freeze({update,synced,finish});
}

/** 🧹️ Lists what changed in the folders `tops` of the overlay since `since` (milliseconds): every file, link and folder whose change time is not before it, by reading each folder once and the status of each entry, never the live tree; a gate that wrote, replaced, deleted or touched a path is named, whatever it ran. Sorted, relative to the checkout. */
export function landGateWritesV1(overlay:string,tops:readonly string[],since:number,fail:()=>Error,signal?:AbortSignal):readonly string[]{
 const found:string[]=[],stack=[...tops];
 while(stack.length>0){
  if(signal?.aborted)throw fail();
  const folder=stack.pop()!,own=lstatSync(join(overlay,folder),{throwIfNoEntry:false});
  if(own===undefined||!own.isDirectory())continue;
  if(own.ctimeMs>=since)found.push(folder);
  let entries:Dirent[];
  try{entries=readdirSync(join(overlay,folder),{withFileTypes:true});}catch{continue;}
  for(const entry of entries){
   const child=folder+"/"+entry.name;
   if(entry.isDirectory())stack.push(child);
   else{const status=lstatSync(join(overlay,child),{throwIfNoEntry:false});if(status===undefined||status.ctimeMs>=since)found.push(child);}
  }
 }
 return found.sort();
}

/** 📒️ Records what the gates wrote into the overlay as the `dirty` paths of its manifest and closes the manifest (`open` ends), so the next refresh restores them from the live tree; a listing that fails or exceeds `maximumDirtyPaths` removes the manifest, so the next run walks. Returns the number of recorded paths, -1 when none could be trusted; never throws, a verdict that is known is never lost to it. */
export function landRecordGateWritesV1(overlay:string,since:number,ports:Pick<LandRefreshPortsV1,"journal"|"text"|"notice"|"signal">):number{
 const manifest=pending(overlay),held=readStageSyncManifestV1(manifest);
 if(ports.journal===null||held===undefined||held.open!==true)return 0;
 try{
  const dirty=landGateWritesV1(overlay,held.roots,since,cancelled,ports.signal);
  if(dirty.length>LAND_REFRESH_POLICY_V1.maximumDirtyPaths){writeStageSyncManifestV1(manifest,undefined);ports.notice(ports.text("progress.refresh.gate-cold",{count:dirty.length}));return -1;}
  const {open:_,...closed}=held;
  writeStageSyncManifestV1(manifest,{...closed,dirty});
  if(dirty.length>0)ports.notice(ports.text("progress.refresh.gate-writes",{count:dirty.length}));
  return dirty.length;
 }catch{
  writeStageSyncManifestV1(manifest,undefined);
  return -1;
 }
}

/** 🏗️ Builds the scratch overlay of a landing with the refresh: a retained overlay is brought up to date from the change journal (or walked), a build without retention or with its own `update` port is the plain build. */
export async function landRefreshedBuildV1(root:string,overlay:string,changeset:LandChangesetV1,ports:LandOverlayPortsV1,limits:LandPolicyV1,refresh:LandRefreshPortsV1):Promise<void>{
 if(!limits.overlay.retain||ports.update!==undefined){await landBuildOverlayV1(root,overlay,changeset,ports,limits);return;}
 const begin=refresh.now(),prepared=await landPrepareRefreshV1({root,overlay,staged:changeset.entries.map(entry=>entry.path),warm:existsSync(join(overlay,landOverlayMarkerV1))},refresh);
 await landBuildOverlayV1(root,overlay,changeset,{...ports,update:prepared.update,synced:prepared.synced},limits);
 prepared.finish(Math.round((refresh.now()-begin)/100)/10);
}
'''

TEST_TEXT = '''import Ajv from "ajv";
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {lstatSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,renameSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {landCloneTreeV1,landUpdateTreeV1} from "../../🟦️.ts";
import {readStageSyncManifestV1} from "../../../🎭️stage-run/🔁️change-sync/🟦️.ts";
import {LAND_REFRESH_POLICY_V1,landExcludedPathsV1,landGateWritesV1,landPrepareRefreshV1,landRecordGateWritesV1,type LandRefreshPortsV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️refresh-scenarios.json" with {type:"json"};

type Row=readonly["a"|"m"|"r"|"n",0|1,string];
type Op=Readonly<{op:string;path?:string;content?:string;from?:string;to?:string}>;
type Gate=Readonly<{path:string;content:string|null}>;
type Verdict=Readonly<{name:string;rows:readonly Row[];live:Record<string,string>;overlay:Record<string,string>;resumed:Record<string,string>;agree:boolean}>;

const oracle=join(import.meta.dir,"🐍️refresh-model.py"),digester=join(import.meta.dir,"../../../🧪️tests/♻️overlay-update/🐍️tree-digest.py"),scenarios=join(import.meta.dir,"🔣️refresh-scenarios.json");
const digest=(folder:string):string=>spawnSync("python3",["-I",digester,folder],{encoding:"utf8",maxBuffer:1<<26}).stdout.trim();
const put=(root:string,path:string,text:string,time:number):void=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);utimesSync(join(root,path),time,time);};
const files=(root:string):Record<string,string>=>Object.fromEntries(readdirSync(root,{recursive:true}).map(path=>String(path).split("\\\\").join("/")).filter(path=>lstatSync(join(root,path)).isFile()).map(path=>[path,readFileSync(join(root,path),"utf8")]));
const apply=(root:string,ops:readonly Op[]):void=>{
 for(const [index,op] of ops.entries()){
  if(op.op==="write")put(root,op.path!,op.content!,2000+index);
  else if(op.op==="delete")rmSync(join(root,op.path!));
  else if(op.op==="rmdir")rmSync(join(root,op.path!),{recursive:true});
  else{mkdirSync(dirname(join(root,op.to!)),{recursive:true});renameSync(join(root,op.from!),join(root,op.to!));}
 }
};
const countdown=(reads:number):AbortSignal=>{let seen=0;return {get aborted(){return ++seen>reads;}} as unknown as AbortSignal;};
const journal=(log:readonly Row[],names:readonly string[])=>({
 cursor:async()=>({epoch:"0123456789abcdef",seq:log.length}),
 since:async(from:{epoch:string;seq:number})=>({exact:true,cursor:{epoch:"0123456789abcdef",seq:log.length},rows:log.slice(from.seq)}),
 excluder:()=>(path:string)=>path.split("/").some(part=>names.includes(part)),
}) as never;
const ports=(log:readonly Row[],names:readonly string[],notices:string[]):LandRefreshPortsV1=>({journal:journal(log,names),now:()=>5000,render:code=>code,text:(key,values)=>key+JSON.stringify(values??{}),notice:line=>{notices.push(line);}});

test("the refresh policy satisfies its closed schema",()=>{
 expect(new Ajv({strict:false}).validate({...schema.definitions.Policy,definitions:schema.definitions},LAND_REFRESH_POLICY_V1)).toBe(true);
 expect(LAND_REFRESH_POLICY_V1.progressEveryFolders).toBeGreaterThan(0);
});

test("a manifest whose gates were never listed is not trusted, and a listing that fails or is too large leaves none",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"land-open-"));
 try{
  const live=join(directory,"live"),overlay=join(directory,"overlay"),log:Row[]=[],notices:string[]=[],manifest=overlay+".sync.json";
  put(live,"lib/a.ts","a\\n",1000);
  const first=await landPrepareRefreshV1({root:live,overlay,staged:[],warm:false},ports(log,[],notices));
  await landCloneTreeV1(join(live,"lib"),join(overlay,"lib"));
  first.synced("lib");first.finish(0);
  expect(readStageSyncManifestV1(manifest)?.open).toBe(true);
  notices.length=0;
  await landPrepareRefreshV1({root:live,overlay,staged:[],warm:true},ports(log,[],notices));
  expect(notices.at(-1)).toContain("progress.refresh.full");
  expect(readStageSyncManifestV1(manifest)).toBeUndefined();
  const again=await landPrepareRefreshV1({root:live,overlay,staged:[],warm:false},ports(log,[],notices));
  again.synced("lib");again.finish(0);
  expect(landRecordGateWritesV1(overlay,0,ports(log,[],notices))).toBe(2);
  expect(landGateWritesV1(overlay,["lib"],Date.now()+60000,()=>new Error("cancelled"))).toEqual([]);
  expect(()=>landGateWritesV1(overlay,["lib"],0,()=>new Error("cancelled"),{aborted:true} as AbortSignal)).toThrow("cancelled");
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("the folders and files the journal never reports are found by listing folders, never entering an excluded folder",()=>{
 const directory=mkdtempSync(join(tmpdir(),"land-excluded-"));
 try{
  put(directory,"lib/a.ts","a",1000);put(directory,"lib/node_modules/m.js","m",1000);put(directory,"lib/b/node_modules/n/o.js","o",1000);put(directory,"lib/b/c.ts","c",1000);
  expect(landExcludedPathsV1(directory,"lib",path=>path.split("/").some(part=>part==="node_modules"),()=>new Error("cancelled"))).toEqual(["lib/b/node_modules","lib/node_modules"]);
  expect(()=>landExcludedPathsV1(directory,"lib",()=>false,()=>new Error("cancelled"),{aborted:true} as AbortSignal)).toThrow("cancelled");
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("a journal-driven refresh of a warm overlay equals a full walk of the live tree: rename, delete, unreported folders, reverted staged files and an interruption (fixture and python oracle)",async()=>{
 const verdicts=JSON.parse(spawnSync("python3",["-I",oracle,scenarios],{encoding:"utf8",maxBuffer:1<<26}).stdout) as readonly Verdict[];
 expect(verdicts.map(verdict=>verdict.name)).toEqual(fixture.scenarios.map(scenario=>scenario.name));
 for(const [index,scenario] of fixture.scenarios.entries()){
  const verdict=verdicts[index]!,directory=mkdtempSync(join(tmpdir(),"land-refresh-"));
  expect(verdict.agree,scenario.name).toBe(true);
  try{
   const live=join(directory,"live"),overlay=join(directory,"overlay"),full=join(directory,"full"),log:Row[]=[],notices:string[]=[],manifest=overlay+".sync.json",names=scenario.excludedNames;
   for(const [path,text] of Object.entries(scenario.base))put(live,path,text,1000);
   const first=await landPrepareRefreshV1({root:live,overlay,staged:scenario.staged,warm:false},ports(log,names,notices));
   await landCloneTreeV1(join(live,"lib"),join(overlay,"lib"));
   first.synced("lib");first.finish(0);
   for(const path of scenario.staged)put(overlay,path,"STAGED\\n",3000);
   await Bun.sleep(30);
   const since=Date.now();
   await Bun.sleep(30);
   for(const write of scenario.gate as readonly Gate[]){if(write.content===null)rmSync(join(overlay,write.path));else put(overlay,write.path,write.content,5000);}
   const recorded=landRecordGateWritesV1(overlay,since,ports(log,names,notices)),dirty=readStageSyncManifestV1(manifest);
   expect(dirty?.open,scenario.name).toBeUndefined();
   if(scenario.gate.length>0){
    expect(recorded,scenario.name).toBeGreaterThan(0);
    for(const write of scenario.gate as readonly Gate[])expect(dirty?.dirty,scenario.name).toContain(write.content===null?dirname(write.path):write.path);
    expect(dirty?.dirty,scenario.name).not.toContain("lib/keep.ts");
   }else expect(dirty?.dirty,scenario.name).toEqual([]);
   apply(live,scenario.ops as readonly Op[]);log.push(...verdict.rows);
   expect(files(live),scenario.name).toEqual(verdict.live);
   let refresh=await landPrepareRefreshV1({root:live,overlay,staged:[],warm:true},ports(log,names,notices));
   if(scenario.interruptAfter!==null){
    await expect(refresh.update(join(live,"lib"),join(overlay,"lib"),countdown(scenario.interruptAfter)),scenario.name).rejects.toBeDefined();
    expect(readStageSyncManifestV1(manifest)?.seq,scenario.name).toBe(0);
    notices.length=0;
    refresh=await landPrepareRefreshV1({root:live,overlay,staged:[],warm:true},ports(log,names,notices));
   }
   expect(notices.at(-1),scenario.name).toContain("progress.refresh.journal");
   await refresh.update(join(live,"lib"),join(overlay,"lib"));
   refresh.synced("lib");refresh.finish(0);
   await landUpdateTreeV1(join(live,"lib"),join(full,"lib"));
   expect(digest(overlay),scenario.name).toBe(digest(full));
   expect(files(overlay),scenario.name).toEqual(verdict.live);
   expect(files(overlay),scenario.name).toEqual(verdict.resumed);
  }finally{rmSync(directory,{recursive:true,force:true});}
 }
},60000);
'''

OLD_ROW_PORT = "export type LandOverlayPortsV1=Readonly<{update?:(source:string,target:string,signal?:AbortSignal)=>Promise<void>;"
NEW_ROW_PORT = "export type LandOverlayPortsV1=Readonly<{update?:(source:string,target:string,signal?:AbortSignal)=>Promise<void>;synced?:(name:string)=>void;"

TEXT_ANCHOR = '''    "progress.overlay": {
      "en": "Building the scratch overlay in {directory}",
      "de": "Baue das Scratch-Overlay in {directory}"
    },
'''
TEXT_NEW = TEXT_ANCHOR + '''    "progress.refresh.journal": {
      "en": "Refreshing the scratch overlay from the change journal: {rows} change(s)",
      "de": "Frische das Scratch-Overlay aus dem Änderungsjournal auf: {rows} Änderung(en)"
    },
    "progress.refresh.full": {
      "en": "Walking the live tree for the scratch overlay: {reason}",
      "de": "Durchlaufe den Live-Baum für das Scratch-Overlay: {reason}"
    },
    "progress.refresh.walk": {
      "en": "Walked {count} folder(s) of {folder}",
      "de": "{count} Ordner von {folder} durchlaufen"
    },
    "progress.refresh.done": {
      "en": "Scratch overlay up to date after {seconds} s",
      "de": "Scratch-Overlay aktuell nach {seconds} s"
    },
    "progress.refresh.gate-writes": {
      "en": "The gates wrote {count} path(s) into the overlay; the next refresh restores them from the live tree",
      "de": "Die Prüfschritte schrieben {count} Pfad(e) ins Overlay; der nächste Abgleich stellt sie aus dem Live-Baum wieder her"
    },
    "progress.refresh.gate-cold": {
      "en": "The gates wrote {count} path(s) into the overlay, too many to track; the next refresh walks the live tree",
      "de": "Die Prüfschritte schrieben {count} Pfad(e) ins Overlay, zu viele zum Verfolgen; der nächste Abgleich durchläuft den Live-Baum"
    },
'''

REASON_FUNCTION = '''
/** 🧭️ Renders the reason of a full walk of an overlay (a refusal of the change journal or a rule of the sync) in the chosen language; an unknown code is shown as it is. */
export const stageRunReasonV1=(language:"en"|"de",code:string,detail?:string):string=>{
 const key=("sync.reason."+code) as StageRunTextKeyV1;
 return key in texts.messages?stageRunTextV1(language,key,texts.messages[key].en.includes("{detail}")?{detail:detail??""}:{}):stageRunTextV1(language,"sync.reason.other",{code,detail:detail??""});
};
'''

REASON_CLOSURE = '''  const reason=(code:string,detail?:string):string=>{const key=("sync.reason."+code) as StageRunTextKeyV1;return key in texts.messages?text(key,texts.messages[key].en.includes("{detail}")?{detail:detail??""}:{}):text("sync.reason.other",{code,detail:detail??""});};'''


def overlay_edits(text):
    text = sub(text, OLD_ROW_PORT, NEW_ROW_PORT)
    text = sub(text, "Reads write no file system event, so a run whose tree barely changed", "`visit` is told every folder it enters and a cancellation is honoured before every entry. Reads write no file system event, so a run whose tree barely changed")
    text = sub(text, "export async function landUpdateTreeV1(source:string,target:string,signal?:AbortSignal):Promise<void>{", "export async function landUpdateTreeV1(source:string,target:string,signal?:AbortSignal,visit?:(directory:string)=>void):Promise<void>{")
    text = sub(text, ' if(signal?.aborted)throw new Error("cancelled");\n const names=new Set(readdirSync(source));', ' if(signal?.aborted)throw new Error("cancelled");\n visit?.(source);\n const names=new Set(readdirSync(source));')
    text = sub(text, "  const from=join(source,name),to=join(target,name),entry=lstatSync(from);\n", '  if(signal?.aborted)throw new Error("cancelled");\n  const from=join(source,name),to=join(target,name),entry=lstatSync(from);\n')
    text = sub(text, "  if(entry.isDirectory()){await landUpdateTreeV1(from,to,signal);continue;}", "  if(entry.isDirectory()){await landUpdateTreeV1(from,to,signal,visit);continue;}")
    return sub(text, "  else if(existsSync(source))copyFileSync(source,join(overlay,name));\n }", "  else if(existsSync(source))copyFileSync(source,join(overlay,name));\n  ports.synced?.(name);\n }")


def run_edits(text):
    text = sub(text, 'import {refuseStageRunV1,stageRunTextV1,type StageRunTextKeyV1} from "./📖️texts/🟦️.ts";\nimport texts from "./📖️texts/🔣️.json" with {type:"json"};\n', 'import {refuseStageRunV1,stageRunReasonV1,stageRunTextV1,type StageRunTextKeyV1} from "./📖️texts/🟦️.ts";\n')
    text = sub(text, REASON_CLOSURE, "  const reason=(code:string,detail?:string):string=>stageRunReasonV1(request.language,code,detail);")
    assert "texts.messages" not in text and "texts." not in text.replace("📖️texts/", "")
    return text


def sync_edits(text):
    text = sub(text, "roots:readonly string[];staged:readonly string[]}>;\n/** 🗺️", "roots:readonly string[];staged:readonly string[];excluded?:readonly string[];dirty?:readonly string[];open?:boolean}>;\n/** 🗺️")
    return text


def sync_schema_edits(text):
    text = sub(text, '"staged": {"type": "array", "items": {"type": "string", "minLength": 1}}', '"staged": {"type": "array", "items": {"type": "string", "minLength": 1}},\n        "excluded": {"type": "array", "items": {"type": "string", "minLength": 1}},\n        "dirty": {"type": "array", "items": {"type": "string", "minLength": 1}},\n        "open": {"type": "boolean"}')
    text = sub(text, "only a full walk removes the manifest until it completes.", "only a full walk removes the manifest until it completes. The optional `excluded` lists the files and folders below the synced roots that the journal never reports (a land overlay copies them, so its refresh lists the folders of its roots to find them and re-judges the recorded ones). The optional `dirty` lists the paths the gates of a landing wrote into the overlay (re-judged by the next refresh) and `open` marks a manifest whose gates have not been listed yet, which no run trusts.")
    return sub(text, "nur ein voller Lauf entfernt das Manifest bis zu seinem Ende.", "nur ein voller Lauf entfernt das Manifest bis zu seinem Ende. Das optionale `excluded` nennt die Dateien und Ordner unter den abgeglichenen Wurzeln, die das Journal nie meldet (ein Land-Overlay kopiert sie, daher listet sein Auffrischen die Ordner seiner Wurzeln auf, um sie zu finden, und beurteilt die vermerkten erneut). Das optionale `dirty` nennt die Pfade, die die Prüfschritte einer Landung ins Overlay geschrieben haben (vom nächsten Abgleich neu beurteilt), und `open` kennzeichnet ein Manifest, dessen Prüfschritte noch nicht aufgelistet sind und dem kein Lauf traut.")


def land_schema_edits(text):
    return sub(text, "only a cold build that dies leaves the overlay cold. false restores the clone per run.", "only a cold build that dies leaves the overlay cold. With a change journal the in-place update replays only the journalled changes of the live tree and the folders the journal never reports (see the refresh policy under the overlay); a journal that cannot vouch leads to the walk. false restores the clone per run.")


def flow_edits(text):
    text = sub(text, 'import {landBuildOverlayV1,landRemoveOverlayV1,landPauseV1} from "../🪟️overlay/🟦️.ts";', 'import {landRemoveOverlayV1,landPauseV1} from "../🪟️overlay/🟦️.ts";\nimport {LAND_REFRESH_POLICY_V1,landRecordGateWritesV1,landRefreshedBuildV1} from "../🪟️overlay/🔄️refresh/🟦️.ts";\nimport type {StageSyncJournalV1} from "../🎭️stage-run/🔁️change-sync/🟦️.ts";\nimport {stageRunReasonV1} from "../🎭️stage-run/📖️texts/🟦️.ts";')
    text = sub(text, "healthy?:(paths:readonly string[],say:(line:string)=>void)=>Promise<unknown>}>;", "healthy?:(paths:readonly string[],say:(line:string)=>void)=>Promise<unknown>;journal?:StageSyncJournalV1|null}>;")
    text = sub(text, "  try{\n   notice(text(\"progress.overlay\",{directory:overlay}));", "  let gated:number|undefined;\n  try{\n   notice(text(\"progress.overlay\",{directory:overlay}));")
    text = sub(text, "}finally{try{const stuck=limits.overlay.retain?undefined:", "}finally{try{if(gated!==undefined&&limits.overlay.retain)landRecordGateWritesV1(overlay,gated,{journal:ports.journal??null,text,notice,...ports.signal?{signal:ports.signal}:{}});const stuck=limits.overlay.retain?undefined:")
    return sub(text, "   await landBuildOverlayV1(root,overlay,changeset,ports,limits);", "   await landRefreshedBuildV1(root,overlay,changeset,ports,limits,{journal:ports.journal??null,now,render:(code,detail)=>stageRunReasonV1(language,code,detail),text,notice,...ports.signal?{signal:ports.signal}:{}});\n   gated=now()-LAND_REFRESH_POLICY_V1.gateSlackMilliseconds;")


def command_edits(text):
    text = sub(text, 'import {landFixedWindowV1,landReadSummariesV1} from "../🚦️admission/🟦️.ts";', 'import {landFixedWindowV1,landReadSummariesV1} from "../🚦️admission/🟦️.ts";\nimport {connectChangeJournalV1} from "../../🏡️resident/📜️journal/🟦️.ts";')
    return sub(text, " return baseline?{remote,baseline:landBaselineV1({root,remote,tests:landTestsV1}),typecheckBaseline:landTypecheckBaselineV1({root,run:landTypecheckLiveV1})}:{remote};", " const journal=connectChangeJournalV1(root,environment);\n return baseline?{remote,journal,baseline:landBaselineV1({root,remote,tests:landTestsV1}),typecheckBaseline:landTypecheckBaselineV1({root,run:landTypecheckLiveV1})}:{remote,journal};")


def texts_edits(text):
    return sub(text, TEXT_ANCHOR, TEXT_NEW)


def stage_texts_edits(text):
    return text.rstrip("\n") + "\n" + REASON_FUNCTION


def build(read):
    source = base(read)
    return {
        OVERLAY: overlay_edits(source(OVERLAY)),
        RUN: run_edits(source(RUN)),
        SYNC: sync_edits(source(SYNC)),
        SYNC_SCHEMA: sync_schema_edits(source(SYNC_SCHEMA)),
        LAND_SCHEMA: land_schema_edits(source(LAND_SCHEMA)),
        FLOW: flow_edits(source(FLOW)),
        COMMAND: command_edits(source(COMMAND)),
        LAND_TEXTS: texts_edits(source(LAND_TEXTS)),
        STAGE_TEXTS: stage_texts_edits(source(STAGE_TEXTS)),
        MODULE: MODULE_TEXT,
        SCHEMA: dump(SCHEMA_VALUE),
        TEST: TEST_TEXT,
        SCENARIOS: dump({"scenarios": SCENARIO_LIST}),
        MODEL: MODEL_TEXT,
    }


def model(out):
    with tempfile.TemporaryDirectory() as directory:
        script, data = Path(directory) / "model.py", Path(directory) / "scenarios.json"
        script.write_text(out[MODEL], encoding="utf-8")
        data.write_text(out[SCENARIOS], encoding="utf-8")
        run = subprocess.run([sys.executable, "-I", str(script), str(data)], capture_output=True, text=True, encoding="utf-8", check=True)
    return json.loads(run.stdout)


def verify(out, read):
    for rel, text in out.items():
        if rel.endswith(".json"):
            json.loads(text)
        assert len(str(STAGE / "tree" / rel)) < 256, rel
    verdicts = model(out)
    assert [row["name"] for row in verdicts] == [row["name"] for row in SCENARIO_LIST]
    assert all(row["agree"] for row in verdicts), [row["name"] for row in verdicts if not row["agree"]]
    assert all(row["rows"] for row in verdicts[:3])
    blind = model({**out, MODEL: out[MODEL].replace('refresh(live,overlay,rows,case["staged"],previous,names,dirty)', 'refresh(live,overlay,rows,case["staged"],previous,names,[])')})
    assert [row["name"] for row in blind if not row["agree"]] == [row["name"] for row in SCENARIO_LIST if row["gate"]], "the gate scenarios must fail without the dirty paths"
    hidden = next(row for row in verdicts if row["name"] == "folders the journal never reports")
    assert "lib/p/node_modules/new.js" in hidden["live"] and not any("node_modules" in path for _, _, path in hidden["rows"])
    source = base(read)
    for rel in (OVERLAY, RUN, SYNC, FLOW, COMMAND, STAGE_TEXTS):
        for left, right in ("{}", "()", "[]"):
            assert out[rel].count(left) - out[rel].count(right) == source(rel).count(left) - source(rel).count(right), (rel, left)
    for rel in (MODULE, TEST):
        for left, right in ("{}", "()", "[]"):
            assert out[rel].count(left) == out[rel].count(right), (rel, left)
    texts = json.loads(out[LAND_TEXTS])["messages"]
    for key in ("progress.refresh.journal", "progress.refresh.full", "progress.refresh.walk", "progress.refresh.done", "progress.refresh.gate-writes", "progress.refresh.gate-cold"):
        assert set(texts[key]) == {"en", "de"}, key
    assert "synced?.(name)" in out[OVERLAY] and "visit?.(source)" in out[OVERLAY]
    assert "stageRunReasonV1(language,code,detail)" in out[FLOW] and "landBuildOverlayV1" not in out[FLOW]
    assert "texts.messages" in out[STAGE_TEXTS] and "excluded?:readonly string[]" in out[SYNC]
    assert json.loads(out[SYNC_SCHEMA])["definitions"]["Manifest"]["properties"]["excluded"]["type"] == "array"


def main():
    read_live = lambda rel: (ROOT / rel).read_text(encoding="utf-8")
    if "--dry" in sys.argv:
        for rel in NEW:
            assert not (ROOT / rel).exists(), rel
        out = build(read_live)
        verify(out, read_live)
        print(f"dry run ok: {len(out)} files, k landed: {landed(read_live)}")
        return
    assert landed(read_live), "land stage k first (land-walk-stage.py), then build this stage"
    if STAGE.exists():
        shutil.rmtree(STAGE)
    subprocess.run(["repo", "land", "checkout", str(STAGE), *CHECKOUT], cwd=ROOT, check=True)
    out = build(read_live)
    verify(out, read_live)
    for rel, text in out.items():
        target = STAGE / "tree" / rel
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
