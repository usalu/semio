#!/usr/bin/env python3
"""Builds the stage "clean-up only from a real checkout" from live as it is now; stops at the first anchor that does not occur exactly once. Run with python3 -I."""
import hashlib, json, os, posixpath, shutil, sqlite3, zlib

HERE = os.path.dirname(os.path.abspath(__file__))
LIVE = "/Users/ueli/Documents/semio"
STAGE = os.path.expanduser("~/.local/share/semio/clean-up-only-from-a-real-checkout-stage")
SAVED = os.path.expanduser("~/.local/share/semio/m03-unsent.sqlite")
LIB = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"
B = LIB + "/🏗️build"
CG = B + "/🧹️cache-gc"
CARGO = LIB + "/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc"
DEPS = LIB + "/⚡️caching/🚀️bootstrap/📦️dependencies"
DOOR = CG + "/🚪️removal-door/🟦️.ts"
SCRATCH = CG + "/🧱️scratch-checkout/🟦️.ts"
JOURNAL = CG + "/📒️journal/🟦️.ts"

files, bases, edited = {}, {}, {}

def live(path):
    full = os.path.join(LIVE, path)
    return open(full, encoding="utf-8").read() if os.path.exists(full) else None

def put(path, text):
    old = live(path)
    bases[path] = None if old is None else hashlib.sha256(old.encode()).hexdigest()
    files[path] = text

def saved(path):
    row = sqlite3.connect(f"file:{SAVED}?mode=ro", uri=True).execute("select z from texts join files on texts.sha256=files.sha256 where files.path=?", (path,)).fetchone()
    return zlib.decompress(row[0]).decode()

def once(text, anchor, path):
    count = text.count(anchor)
    if count != 1:
        raise SystemExit(f"anchor occurs {count} times in {path}:\n{anchor}")

def edit(path, anchor, replacement):
    text = files.get(path)
    if text is None:
        text = live(path)
        if text is None:
            raise SystemExit(f"missing on live: {path}")
        put(path, text)
    once(live(path), anchor, path)
    once(files[path], anchor, path)
    files[path] = files[path].replace(anchor, replacement)

def after(path, anchor, text):
    edit(path, anchor, anchor + text)

def before(path, anchor, text):
    edit(path, anchor, text + anchor)

def imports(path, names, target):
    relative = posixpath.relpath(target, posixpath.dirname(path))
    line = f'import {{{names}}} from "{relative if relative.startswith(".") else "./" + relative}";\n'
    text = files.get(path) or live(path)
    if path not in files:
        put(path, text)
    at = 0 if files[path].startswith("import ") else files[path].index("\nimport ") + 1
    files[path] = files[path][:at] + line + files[path][at:]

def door(path, names="guardMachineRemovalV1"):
    imports(path, names, DOOR)

def new(name):
    return open(os.path.join(HERE, "new", name), encoding="utf-8").read()

# new files
put(SCRATCH, new("scratch-checkout.ts"))
put(CG + "/🧱️scratch-checkout/🧬️schema/🔣️.json", new("scratch-checkout.schema.json"))
put(CG + "/🧱️scratch-checkout/🧪️tests/🔣️.json", new("scratch-checkout.cases.json"))
put(CG + "/🧱️scratch-checkout/🧪️tests/🟦️.test.ts", new("scratch-checkout.test.ts"))
put(DOOR, new("removal-door.ts"))
put(CG + "/🚪️removal-door/🧪️tests/🟦️.test.ts", new("removal-door.test.ts"))
put(JOURNAL, new("journal.ts"))
put(CG + "/📒️journal/🧬️schema/🔣️.json", new("journal.schema.json"))
put(CG + "/📒️journal/🧪️tests/🟦️.test.ts", new("journal.test.ts"))
put(B + "/🧺️fleet-collect/🧱️scratch-guard/🟦️.ts", new("scratch-guard.ts"))
put(B + "/🧺️fleet-collect/🧱️scratch-guard/🧪️tests/🟦️.test.ts", new("scratch-guard.test.ts"))
put(CG + "/🚪️removal-door/🧪️tests/⌨️ledger.test.ts", new("ledger.test.ts"))
# one naming rule of stage overlays
IDENTITY = B + "/🚉️land/🎭️stage-run/🏷️identity/🟦️.ts"
after(IDENTITY, "export const STAGE_RUN_PROTOCOL_V1=Object.freeze({...schema.definitions.Protocol.const});\n", '\n/** 🏷️ The folder name of a stage overlay, the shape `stageOverlayNameV1` gives it. */\nexport const STAGE_OVERLAY_FOLDER_V1=new RegExp("^"+STAGE_RUN_PROTOCOL_V1.prefix+"[A-Za-z0-9._-]+-[0-9a-f]{"+STAGE_RUN_PROTOCOL_V1.hashCharacters+"}$","u");\n')
SWEEP = CG + "/🪣️stage-sweep/🟦️.ts"
edit(SWEEP, "import {stageOverlayNameV1} from", "import {STAGE_OVERLAY_FOLDER_V1,stageOverlayNameV1} from")
edit(SWEEP, ' folder:new RegExp("^"+escape(protocol.prefix)+"[A-Za-z0-9._-]+-[0-9a-f]{"+protocol.hashCharacters+"}$","u"),\n', " folder:STAGE_OVERLAY_FOLDER_V1,\n")
door(SWEEP)
before(SWEEP, "  request.signal.throwIfAborted();\n  writer.verify();\n  if(!request.record(", '  if(!guardMachineRemovalV1(stage,"stage-overlays",null,"released stage overlay"))return {outcome:"changed"};\n')
before(SWEEP, '    try{await removeCacheTreeV1(join(base,name),ports,"stage-trash:"', '    if(!guardMachineRemovalV1(join(base,name),"stage-trash",null,"set aside by a released overlay"))continue;\n')
after(SWEEP, " const trash=async(name:string):Promise<void>=>{\n", '  if(!guardMachineRemovalV1(join(folder,name),"stage-trash",null,"set aside by a released overlay"))return;\n')

# the command: a copy runs a dry run
COMMAND = CG + "/⌨️command/🟦️.ts"
imports(COMMAND, "copyCollectionPlanV1", SCRATCH)
door(COMMAND, "copySkipsRemovalV1")
before(COMMAND, "/** 🏗️ Binds the command to the running build CLI", '/** 🚪️ What a test replaces of the command: the environment it judges, the home of the machine\'s user, where it speaks and the collection itself. */\nexport type CacheLedgerDoorV1=Readonly<{environment?:Readonly<Record<string,string|undefined>>;home?:string;write?(line:string):void;collect?(root:string,args:readonly string[]):Promise<void>}>;\n\n')
edit(COMMAND, ").ResourceLeaseControl):Promise<void>{\n const routing=await import(", """).ResourceLeaseControl,door:CacheLedgerDoorV1={}):Promise<void>{
 const environment=door.environment??process.env,facts={workspace:root,environment,...door.home===undefined?{}:{home:door.home}},speak=door.write??writeResultLineV1;
 if(args.includes("--idle")&&!args.includes("--dry-run")&&copySkipsRemovalV1("repo cache gc --idle",undefined,{checkout:root,environment,write:speak,...door.home===undefined?{}:{home:door.home}}))return;
 const planned=copyCollectionPlanV1(args,facts,id=>{const area=cacheLedgerV1().areas.find(row=>row.id===id);return area?.directory===undefined?undefined:join(cacheRootDirectoryV1(root,cacheLedgerV1(),area.root),area.directory);},resolveLanguageV1(CATALOG_LANGUAGES_V1,args,environment).language);
 if(planned.said!==undefined){(args.includes("--json")?(line:string)=>{process.stderr.write(line+"\\n");}:speak)(planned.said);process.exitCode=planned.exitCode;args=planned.args;}
 if(door.collect!==undefined){await door.collect(root,args);return;}
 const routing=await import(""")

# the ledger's own removals are journalled
RUNNER = CG + "/🏃️runner/🟦️.ts"
door(RUNNER)
before(RUNNER, '    try{if(request.inodePressure===undefined)await removeCacheTreeV1(path,ports,"remove:"+label);', "    if(!guardMachineRemovalV1(path,plan.id,removal.bytes,String(removal.reason))){kept++;continue;}\n")

# removers
ADMISSIONS = CARGO + "/📖️admissions/🟦️.ts"
door(ADMISSIONS, "machineRemovalRunV1")
edit(ADMISSIONS, " const drop=(path:string,bytes:number):void=>{try{rmSync(path,{force:true});removed++;freedBytes+=bytes;}catch{}};\n", ' const removal=machineRemovalRunV1(base,"cargo-admissions","older than its retention or over the byte bound");\n const drop=(path:string,bytes:number):void=>{if(!removal.admit())return;try{rmSync(path,{force:true});removed++;freedBytes+=bytes;removal.removed(bytes);}catch{}};\n')
before(ADMISSIONS, " return Object.freeze({removed,freedBytes,keptBytes,keptFiles:kept.length-index});", " removal.close();\n")

SUPER = CARGO + "/🪢️supersession/🟦️.ts"
door(SUPER, "machineRemovalRunV1")
edit(SUPER, " const removed:Row[]=[];let removedFiles=0;\n", ' const removed:Row[]=[],removal=machineRemovalRunV1(root,"cargo-unit-declarations","stale, unreached, aged or surplus");let removedFiles=0;\n')
edit(SUPER, '   options.onStep?.("before-remove");\n', '   if(!removal.admit())continue;\n   let size=0;for(const name of names)try{size+=statSync(join(row.directory,name)).size;}catch{}\n   options.onStep?.("before-remove");\n')
edit(SUPER, "   removed.push(row);\n", "   removed.push(row);removal.removed(size);\n")
before(SUPER, " if(removed.length>0){const dropped=dropSpooledJobsV1(", " removal.close();\n")

GROWTH = CARGO + "/🔮️growth/🟦️.ts"
door(GROWTH)
edit(GROWTH, "for(const directory of incrementalDirectoriesV1(paths.build))rmSync(directory,{recursive:true,force:true});", 'for(const directory of incrementalDirectoriesV1(paths.build))if(guardMachineRemovalV1(directory,"cargo-incremental",null,"the lane mode keeps no incremental state"))rmSync(directory,{recursive:true,force:true});')

TREE = CARGO + "/📏️tree/🟦️.ts"
door(TREE)
edit(TREE, """export async function removeCargoGcTreeV1(path:string,control:CargoGcControlV1,root?:string):Promise<void>{
 control.signal?.throwIfAborted();
 if(root!==undefined)assertCargoGcRemovalV1(path,root);
 if(control.remove)await control.remove(path);
 else await removeTreeResilientV1(path);
}""", """export async function removeCargoGcTreeV1(path:string,control:CargoGcControlV1,root?:string,run?:Readonly<{admit():boolean}>):Promise<boolean>{
 control.signal?.throwIfAborted();
 if(root!==undefined){
  assertCargoGcRemovalV1(path,root);
  if(!(run===undefined?guardMachineRemovalV1(path,"cargo-units",null,"unit cache collection"):run.admit()))return false;
 }
 if(control.remove)await control.remove(path);
 else await removeTreeResilientV1(path);
 return true;
}""")
LANES = CARGO + "/🪦️lane-units/🟦️.ts"
door(LANES, "machineRemovalRunV1")
edit(LANES, "  for(const path of plan.superseded){\n", '  const removal=machineRemovalRunV1(root,"cargo-units","superseded unit of a lane");\n  for(const path of plan.superseded){\n')
edit(LANES, "   try{await removeCargoGcTreeV1(path,options,root);removed++;freedBytes+=bytes;crates.add(dirname(path));}finally{", "   try{if(!await removeCargoGcTreeV1(path,options,root,removal))continue;removal.removed(bytes);removed++;freedBytes+=bytes;crates.add(dirname(path));}finally{")
before(LANES, "  for(const crate of crates)try{", "  removal.close();\n")
LEFT = CARGO + "/🧹️relayout-leftovers/🟦️.ts"
door(LEFT, "machineRemovalRunV1")
edit(LEFT, " for(const path of planned){\n", ' const removal=machineRemovalRunV1(root,"cargo-units","leftover of an earlier layout");\n for(const path of planned){\n')
edit(LEFT, "   await removeCargoGcTreeV1(path,options,root);\n", "   if(!await removeCargoGcTreeV1(path,options,root,removal))continue;\n   removal.removed(Number.isSafeInteger(bytes)?bytes:0);\n")
before(LEFT, " return Object.freeze({dryRun:options.dryRun,leftovers:measured.length", " removal.close();\n")
INC = CARGO + "/🌱️incremental/🟦️.ts"
door(INC, "machineRemovalRunV1")
edit(INC, " for(const row of plan){\n  options.signal?.throwIfAborted();\n", ' const removal=machineRemovalRunV1(store,"cargo-incremental","idle, over budget or freed under pressure");\n for(const row of plan){\n  options.signal?.throwIfAborted();\n')
edit(INC, "  try{await removeCargoGcTreeV1(row.path,options,store);", "  try{if(!await removeCargoGcTreeV1(row.path,options,store,removal))continue;removal.removed(row.bytes);")
before(INC, " for(const crate of crates)try{if(!readdirSync(crate).length)", " removal.close();\n")
TEMP = CARGO + "/🗑️temporaries/🟦️.ts"
door(TEMP, "machineRemovalRunV1")
edit(TEMP, " for(const file of planned){\n", ' const removal=machineRemovalRunV1(root,"cargo-temporaries","old temporary of a lane");\n for(const file of planned){\n')
edit(TEMP, "   await removeCargoGcTreeV1(file.path,options,root);\n", "   if(!await removeCargoGcTreeV1(file.path,options,root,removal))continue;\n   removal.removed(file.bytes);\n")
before(TEMP, " for(const[lane,row]of[...perLane].sort(", " removal.close();\n")

COLLECTION = DEPS + "/♻️collection/🟦️.ts"
door(COLLECTION)
edit(COLLECTION, " await walk(path);\n return removed;\n", ' if(!guardMachineRemovalV1(path,"dependency-generations",null,"retired dependency generation"))return 0;\n await walk(path);\n return removed;\n')
CONCURRENT = DEPS + "/🚦️concurrent/💾️storage/🟦️.ts"
door(CONCURRENT)
edit(CONCURRENT, "check();try{rmSync(join(directory,name),{recursive:true,force:true});removed++;}catch{}}", 'check();try{if(guardMachineRemovalV1(join(directory,name),"dependency-temporaries",null,"stale temporary")){rmSync(join(directory,name),{recursive:true,force:true});removed++;}}catch{}}')
STORE = DEPS + "/💾️storage/🟦️.ts"
door(STORE)
after(STORE, "export async function purgeJavascriptDependencyBunCacheV1(root:string,tick:(removed:number)=>Promise<void>):Promise<number>{", 'if(!guardMachineRemovalV1(root,"bun-cache",null,"asked to free room"))return 0;')

TICKET = B + "/🌐️remote-execution/🛰️sidecar/🚦️ready/🧹️ticket-generated/🟦️.ts"
door(TICKET)
edit(TICKET, "erase=options.remove??((path:string)=>rm(path,{recursive:true,force:true,maxRetries:2}));", 'erase=options.remove??(async(path:string)=>{if(guardMachineRemovalV1(path,"ticket-generated",null,"generated output of a finished ticket"))await rm(path,{recursive:true,force:true,maxRetries:2});});')

COLLECTOR = B + "/🗄️cas/🧹️collector/🟦️.ts"
door(COLLECTOR, "machineRemovalRunV1")
after(COLLECTOR, "export async function collectCasV1(options:CasCollectOptionsV1):Promise<CasCollectionV1>{\n", ' const removal=machineRemovalRunV1(options.root,"cas","expired, over its area or over the host budget"),refused=options.dryRun!==true&&!removal.admit();\n if(refused)options={...options,dryRun:true};\n')
edit(COLLECTOR, "  if(totals.plannedBytes<=0&&!heldNeed){\n   await compactAll(", "  if(totals.plannedBytes<=0&&!heldNeed){\n   if(!refused)await compactAll(")
edit(COLLECTOR, "try{await unlink(row.path);evicted++;dropped(row);", "try{await unlink(row.path);evicted++;dropped(row);removal.removed(row.size);")
edit(COLLECTOR, "try{await unlink(entry.path);evicted++;dropped(entry);", "try{await unlink(entry.path);evicted++;dropped(entry);removal.removed(entry.size);")
edit(COLLECTOR, " }finally{await release();}\n}", " }finally{removal.close();await release();}\n}")

RECLAIM = B + "/🗄️cas/🪦️reclaim/🟦️.ts"
door(RECLAIM, "machineRemovalRunV1")
before(RECLAIM, " const now=options.now??Date.now,fan=store.policy.fanOutHexLength", ' const removal=machineRemovalRunV1(store.root,"cas","no entry references it any more");\n')
edit(RECLAIM, "   if(await leasedNow(hash)){leased++;continue;}\n   dropCasKeepersSyncV1(", "   if(await leasedNow(hash)){leased++;continue;}\n   if(!removal.admit())continue;\n   dropCasKeepersSyncV1(")
edit(RECLAIM, "   options.onReclaimed?.(hash,info.size);\n", "   removal.removed(info.size);\n   options.onReclaimed?.(hash,info.size);\n")
before(RECLAIM, " return Object.freeze({entries,bytes,pinned,held:kept", " removal.close();\n")

FULL = B + "/🗄️cas/🆘️full-disk/🟦️.ts"
door(FULL, "copySkipsRemovalV1")
after(FULL, " if(partition===undefined||partition.freeBytes>=(ports.reserveBytes??CAS_FULL_DISK_RESERVE_BYTES_V1))return false;\n", ' if(ports.collect===undefined&&copySkipsRemovalV1("collection of the full host store",root,{checkout:ports.workspace,environment:ports.environment,write:ports.write}))return false;\n')

IMAGES = CG + "/🧟️orphan-images/🟦️.ts"
door(IMAGES)
after(IMAGES, "  detach:async(device,force,image)=>{\n", '   if(!guardMachineRemovalV1(image,"orphan-images",null,"attached image nobody holds"))return false;\n')
STATES = CG + "/🧟️orphan-state-roots/🟦️.ts"
door(STATES)
after(STATES, "  remove:async root=>{", 'if(!guardMachineRemovalV1(root,"orphan-state-roots",null,"state root nobody uses"))return;')
CUT = CG + "/🪦️source-cut-products/🟦️.ts"
door(CUT)
edit(CUT, " let freed=0;\n for(const name of verdict.retire){\n", " let freed=0,gone=0;\n for(const name of verdict.retire){\n")
edit(CUT, "  const path=guard(join(base,name));\n  freed+=bytesBelow(path,{left:1_000_000});\n  await rm(path,{recursive:true,force:true,maxRetries:policy.removeRetries});\n", '  const path=guard(join(base,name));\n  if(!guardMachineRemovalV1(path,"source-cut-products",null,"products of a dead source cut"))continue;\n  freed+=bytesBelow(path,{left:1_000_000});\n  await rm(path,{recursive:true,force:true,maxRetries:policy.removeRetries});\n  gone++;\n')
edit(CUT, ' return outcome("retired",verdict.retire.length,freed);', ' return outcome("retired",gone,freed);')
JOURNALS = CG + "/🚰️reclaim/🟦️.ts"
door(JOURNALS)
after(JOURNALS, "  if(signal.aborted){cancelled=true;break;}\n", '  if(!guardMachineRemovalV1(directory,"build-journals",group.bytes,"journal of an abandoned build"))continue;\n')
RUNS = CG + "/🏃️component-runs/🟦️.ts"
door(RUNS)
edit(RUNS, "if(whole){freed+=bytesBelow(path,{left:1_000_000});await rm(", 'if(whole){if(!guardMachineRemovalV1(path,"component-runs",null,"run that ended or died"))continue;freed+=bytesBelow(path,{left:1_000_000});await rm(')
before(RUNS, "    freed+=bytesBelow(target,{left:1_000_000});\n", '    if(!guardMachineRemovalV1(target,"component-runs",null,"trimmed from a finished run"))continue;\n')

BIRTHS = B + "/🌡️host-capacity/🧹️disk-recovery/🥚️leaked-births/🟦️.ts"
door(BIRTHS)
after(BIRTHS, "remove:async directory=>{", 'if(!guardMachineRemovalV1(directory,"leaked-births",null,"leaked image birth"))return;')
BOUNDS = B + "/🌡️host-capacity/🧹️disk-recovery/🧺️bounds/🟦️.ts"
door(BOUNDS)
edit(BOUNDS, "  if(!dryRun)await rm(path,{recursive:true,force:true});\n", '  if(!dryRun){if(!guardMachineRemovalV1(path,"machine-bounds",null,"over its age or count bound"))continue;await rm(path,{recursive:true,force:true});}\n')
COMPILED = B + "/🌡️host-capacity/🧹️disk-recovery/🧺️bounds/📦️compiled-cache/🟦️.ts"
door(COMPILED, "machineRemovalRunV1")
edit(COMPILED, " let files=0,bytes=0;\n for(const entry of entries){\n", ' let files=0,bytes=0;\n const removal=machineRemovalRunV1(root,"compiled-cache","over its age or size bound");\n for(const entry of entries){\n')
before(COMPILED, "  if(options.dryRun!==true&&!await unlink(entry.path)", "  if(options.dryRun!==true&&!removal.admit())continue;\n")
edit(COMPILED, "  files++;bytes+=entry.bytes;\n", "  files++;bytes+=entry.bytes;\n  if(options.dryRun!==true)removal.removed(entry.bytes);\n")
before(COMPILED, " return{files,bytes};\n", " removal.close();\n")

REAL = B + "/🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts"
door(REAL, "copySkipsRemovalV1,guardMachineRemovalV1")
edit(REAL, "&&!dryRun)await rm(base,{force:true});continue;}", '&&!dryRun&&guardMachineRemovalV1(base,"land-checkouts",null,"record without its overlay base"))await rm(base,{force:true});continue;}')
edit(REAL, "     if(orphaned&&!dryRun){\n", '     if(orphaned&&!dryRun&&guardMachineRemovalV1(base,"land-checkouts",null,"overlay base whose checkout is gone")){\n')
after(REAL, " if(environment[DISK_RECOVERY_POLICY_V1.environmentChild]===\"1\")return;\n", ' if(executable===undefined&&copySkipsRemovalV1("disk recovery collector",undefined,{checkout:workspace,environment}))return;\n')
edit(REAL, " return Object.freeze(rows.map(bind));\n", ' const asking={checkout:context.workspace,environment:context.environment};\n return Object.freeze(rows.map(bind).map(writer=>{const collect=writer.collect;return collect===undefined?writer:{...writer,collect:(request:Parameters<typeof collect>[0])=>!dryRun&&copySkipsRemovalV1("disk recovery "+writer.row.id,writer.root,asking)?Promise.resolve(0):collect(request)};}));\n')

LAUNCH = CG + "/🚀️launch/🟦️.ts"
door(LAUNCH, "copySkipsRemovalV1")
before(LAUNCH, " const area=ledger.areas.find(row=>row.id===target.area),soft=", ' if(overrides.start===undefined&&copySkipsRemovalV1("background collector "+target.name,undefined,{checkout:workspace,environment:ports.environment}))return "throttled";\n')
before(LAUNCH, " const work=(async():Promise<GraphReliefV1>=>{\n", ' if(options.ports?.run===undefined&&copySkipsRemovalV1("relief of the graph image",undefined,{checkout:workspace,environment:ports.environment}))return Promise.resolve(none);\n')

SIDECAR = B + "/🌐️remote-execution/🛰️sidecar/🗄️cache/🟦️.ts"
door(SIDECAR, "copySkipsRemovalV1")
edit(SIDECAR, "retire:async(root,nowMs,_signal,rest)=>Number(", 'retire:async(root,nowMs,_signal,rest)=>copySkipsRemovalV1("unit retirement",root,{checkout:context.root,environment})?0:Number(')
edit(SIDECAR, "reclaim:bytes=>runBuildCacheReclaimV1(", 'reclaim:bytes=>copySkipsRemovalV1("cache reclaim",undefined,{checkout:context.root,environment})?Promise.resolve():runBuildCacheReclaimV1(')

WATER = B + "/🌡️host-capacity/🧹️disk-watermark/🔌️real/🟦️.ts"
door(WATER, "copySkipsRemovalV1")
edit(WATER, "  run:request=>runDiskWatermarkReclaimV1(", '  run:request=>copySkipsRemovalV1("disk watermark reclaim",undefined,{checkout:input.workspace,environment})?Promise.resolve({exitCode:0}):runDiskWatermarkReclaimV1(')
before(WATER, '   const{sweepOrphanStateRootsV1,realOrphanStateRootPortsV1,orphanStateRootLineV1}=await import("../../../🧹️cache-gc/🧟️orphan-state-roots/🟦️.ts");\n', '   if(copySkipsRemovalV1("sweep of orphaned state roots",undefined,{checkout:input.workspace,environment}))return[];\n')

FLEET = B + "/🧺️fleet-collect/🔌️real/🟦️.ts"
imports(FLEET, "guardedFleetCollectorsV1", B + "/🧺️fleet-collect/🧱️scratch-guard/🟦️.ts")
edit(FLEET, "collectors:isolatedFleetCollectorsV1({root:input.root,", "collectors:guardedFleetCollectorsV1(input.root,input.environment,isolatedFleetCollectorsV1({root:input.root,")
edit(FLEET, "home:input.environment.HOME}}}),report:input.say,", "home:input.environment.HOME}}}),input.say),report:input.say,")

PRIVATE = B + "/🌡️host-capacity/🧹️disk-recovery/🔌️real/🪟️private-overlay/🟦️.ts"
door(PRIVATE)
edit(PRIVATE, "   const bytes=await options.size(path);await rm(path,", '   const bytes=await options.size(path);if(!guardMachineRemovalV1(path,"private-overlays",bytes,"its launch is gone"))return;await rm(path,')
STAMPS = CARGO + "/🧾️stamps/🟦️.ts"
door(STAMPS, "machineRemovalRunV1")
edit(STAMPS, " let files=0,bytes=0;\n for(const lane of list(lanes)){\n", ' let files=0,bytes=0;\n const removal=machineRemovalRunV1(root,"cargo-stamps","stale stamp of a lane");\n for(const lane of list(lanes)){\n')
edit(STAMPS, "   if(!options.dryRun)rmSync(path,{force:true});\n", "   if(!options.dryRun){if(!removal.admit())continue;rmSync(path,{force:true});removal.removed(sizes.get(path)!);}\n")
before(STAMPS, " return Object.freeze({files,bytes});", " removal.close();\n")
GC = CARGO + "/🟦️.ts"
door(GC)
edit(GC, "export function removeCacheRootV1(root:string):void{rmSync(root,{recursive:true,force:true});}", 'export function removeCacheRootV1(root:string):void{if(guardMachineRemovalV1(root,"cargo-cache-root",null,"asked to remove the cache root"))rmSync(root,{recursive:true,force:true});}')

# the law of the door, held against the live tree of this moment
import re
def current(path):
    return files[path] if path in files else live(path)
def sites(rule, path):
    return len(re.findall(rule, current(path) or ""))
TESTS = CG + "/🚪️removal-door/🧪️tests/"
fixture = json.loads(saved(TESTS + "🔣️.json"))
added = [PRIVATE, STAMPS, GC]
fixture["door"] = sorted([name for name in fixture["door"] if current(LIB + "/" + name) is not None] + [path[len(LIB) + 1:] for path in added])
fixture["classes"]["damaged"] = "Only a stored object that no longer reads as its digest, or the other stored form of one just written."
own = [row for row in fixture["own"] if sites(fixture["removes"], LIB + "/" + row["file"]) > 0]
for name, kind, reason in (
    ("🏗️build/🗄️cas/🗃️store/🗜️compressed/🟦️.ts", "temporary", "Trial files and the half-written object a writer gives up."),
    ("🏗️build/🗄️cas/🗃️store/✍️write/🟦️.ts", "temporary", "The temporary of one object write."),
    ("🏗️build/🗄️cas/🗜️packed/🟦️.ts", "damaged", "A packed object that is damaged."),
    ("🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🍽️serving/📅️promoted/🟦️.ts", "temporary", "The stage file of one publication."),
    ("🏗️build/🧹️cache-gc/🪨️unknown/🟦️.ts", "empty", "Folder trees that hold no file."),
):
    own.append({"file": name, "class": kind, "reason": reason, "sites": 0})
for row in own:
    row["sites"] = sites(fixture["removes"], LIB + "/" + row["file"])
fixture["own"] = [row for row in own if row["sites"] > 0]
put(TESTS + "🔣️.json", json.dumps(fixture, ensure_ascii=False, indent=1) + "\n")
listing = json.loads(saved(TESTS + "📋️listed.json"))
scripts = listing["scripts"]
classified = {LIB + "/" + name for name in fixture["door"] + fixture["gated"] + [row["file"] for row in fixture["own"]]}
framework = os.path.normpath(os.path.join(LIVE, LIB, "../../../.."))
found = []
for root in scripts["roots"]:
    for folder, folders, names in os.walk(os.path.join(framework, root)):
        folders[:] = [name for name in folders if name not in ("🧪️tests", "tests", "node_modules", "🗑️generated", "target", "🔬️tests")]
        for name in names:
            if not re.search(r"(?<!\.test)\.(?:ts|mjs)$", name):
                continue
            path = os.path.relpath(os.path.join(folder, name), LIVE)
            if path not in classified and re.search(scripts["removes"], current(path)):
                found.append(os.path.relpath(os.path.join(folder, name), framework))
scripts["files"] = sorted(found)
put(TESTS + "📋️listed.json", json.dumps(listing, ensure_ascii=False, indent=1) + "\n")

shutil.rmtree(os.path.join(STAGE, "tree"), ignore_errors=True)
for path, text in files.items():
    out = os.path.join(STAGE, "tree", path)
    os.makedirs(os.path.dirname(out), exist_ok=True)
    open(out, "w", encoding="utf-8").write(text)
json.dump({"version":1,"id":"clean-up-only-from-a-real-checkout","lane":"agent","after":[],"title": "Clean-up removes things of the machine only from a real checkout and journals every removal", "bases": bases, "deletes": []}, open(os.path.join(STAGE, "stage.json"), "w", encoding="utf-8"), ensure_ascii=False, indent=1)
long = [p for p in files if len(os.path.join(LIVE, p)) > 256]
print(len(files), "files,", sum(1 for b in bases.values() if b is None), "new", "; too long:", long)
