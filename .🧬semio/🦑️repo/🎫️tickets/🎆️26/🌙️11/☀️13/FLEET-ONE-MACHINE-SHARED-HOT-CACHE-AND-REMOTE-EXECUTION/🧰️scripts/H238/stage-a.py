import json, os, sys
SP = "/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H238/stage/tree"
L = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/"
def path(rel): return os.path.join(SP, L, rel)
def edit(rel, old, new, count=1):
    p = path(rel); s = open(p, encoding="utf8").read()
    if s.count(old) != count: sys.exit("anchor count %d != %d in %s: %s" % (s.count(old), count, rel, old[:70]))
    open(p, "w", encoding="utf8").write(s.replace(old, new))
S = "🧬️schema/🔣️.json"
edit(S, '     "workerMemoryStaleSeconds": 60,\n', '     "workerMemoryStaleSeconds": 60,\n     "workerDiskLowBytes": 25769803776,\n     "workerDiskCriticalBytes": 8589934592,\n     "workerDiskStaleSeconds": 1800,\n')
edit(S, '      "workerMemoryStaleSeconds",\n', '      "workerDiskCriticalBytes",\n      "workerDiskLowBytes",\n      "workerDiskStaleSeconds",\n      "workerMemoryStaleSeconds",\n')
edit(S, '      "workerMemoryStaleSeconds": {\n       "type": "integer",\n       "minimum": 0\n      },\n',
 '      "workerDiskCriticalBytes": {\n       "type": "integer",\n       "minimum": 1\n      },\n      "workerDiskLowBytes": {\n       "type": "integer",\n       "minimum": 1\n      },\n      "workerDiskStaleSeconds": {\n       "type": "integer",\n       "minimum": 0\n      },\n      "workerMemoryStaleSeconds": {\n       "type": "integer",\n       "minimum": 0\n      },\n')
edit(S, '    "finding.worker-swap-high": {',
 '    "finding.worker-disk-low": {\n     "en": "worker {origin} has {free} of {total} free on its disk, below {threshold}; its cache images hold {images}, the local ticket output {tickets}, the largest consumer is {largest}",\n     "de": "Worker {origin} hat {free} von {total} auf seiner Platte frei, unter {threshold}; seine Cache-Images belegen {images}, die lokale Ticket-Ausgabe {tickets}, der größte Verbraucher ist {largest}"\n    },\n    "finding.worker-swap-high": {')
edit(S, '    "summary.level": {', '    "summary.disk": {"en": "disk {free} free", "de": "Platte {free} frei"},\n    "workers.disk": {"en": ", disk {free} of {total} free, images {images}, ticket output {tickets}", "de": ", Platte {free} von {total} frei, Images {images}, Ticket-Ausgabe {tickets}"},\n    "workers.disk.stale": {"en": ", disk reading {age} old, not judged", "de": ", Plattenmessung {age} alt, nicht beurteilt"},\n    "summary.level": {')
edit(S, '{memory}{tree}{mapping}{recent}{host}{refusal}"', '{memory}{tree}{mapping}{recent}{host}{disk}{refusal}"', 1) if False else None
s = open(path(S), encoding="utf8").read()
assert s.count("{memory}{tree}{mapping}{recent}{host}{refusal}") == 2
s = s.replace("{memory}{tree}{mapping}{recent}{host}{refusal}", "{memory}{tree}{mapping}{recent}{host}{disk}{refusal}")
host = '    "hostName": {"description": "The state of the operating system host name'
assert s.count(host) == 2
i = 0; out = []
for part in s.split(host):
    out.append(part)
diskprop = '    "disk": {"description": "What the machine published as `partitions.json` about its volume: free and total bytes, the bytes its cache images hold, the bytes of local ticket output, the largest partition and the age of the reading; absent when nothing readable was published.", "anyOf": [{"type": "null"}, {"$ref": "#/definitions/WorkerDisk"}]},\n'
s = (diskprop + host).join(out)
wd = '''  "WorkerDisk": {
   "description": "The disk of one worker as its `partitions.json` states it: the volume of the checkout (free, total), what the fixed cache images of its partitions hold on that volume, what the local ticket output holds (the `🗑️generated` folders, never replicated) and the largest partition by allocated bytes.",
   "type": "object",
   "additionalProperties": false,
   "required": ["ageSeconds", "freeBytes", "totalBytes", "imagesBytes", "ticketOutputBytes", "largest"],
   "properties": {
    "ageSeconds": {"type": "integer", "minimum": 0},
    "freeBytes": {"type": "integer", "minimum": 0},
    "totalBytes": {"type": "integer", "minimum": 0},
    "imagesBytes": {"type": "integer", "minimum": 0},
    "ticketOutputBytes": {"type": "integer", "minimum": 0},
    "largest": {"anyOf": [{"type": "null"}, {"type": "object", "additionalProperties": false, "required": ["name", "bytes"], "properties": {"name": {"type": "string"}, "bytes": {"type": "integer", "minimum": 0}}}]}
   }
  },
'''
assert s.count('  "WorkerMemory": {') == 1
s = s.replace('  "WorkerMemory": {', wd + '  "WorkerMemory": {')
assert s.count('         "availableMegabytes": {') == 1
s = s.replace('         "availableMegabytes": {', '         "diskFreeBytes": {"type": "integer", "minimum": 0},\n         "availableMegabytes": {')
open(path(S), "w", encoding="utf8").write(s)
json.loads(s)
R = "📥️readers/🟦️.ts"
edit(R, 'import {fleetTextV1} from "../🟦️.ts";', 'import {fleetTextV1} from "../🟦️.ts";\nimport {fleetWorkerDiskV1,type FleetWorkerDiskV1} from "../💽️worker-disk/🟦️.ts";')
edit(R, '/** 🩺️ Workers: every origin of the fleet store judged by',
 '/** 💽️ The disk of every given origin as its `partitions.json` in the fleet store states it (see `fleetWorkerDiskV1`); an origin without a readable, small enough record is absent from the answer. Read-only.\n * @see ../💽️worker-disk/🟦️.ts */\nexport function readFleetWorkerDisksV1(store:string,origins:readonly string[],nowMs:number):ReadonlyMap<string,FleetWorkerDiskV1>{\n const rows=new Map<string,FleetWorkerDiskV1>();\n for(const origin of origins)try{\n  const file=join(store,"v1","origins",origin,"partitions.json");\n  if(statSync(file).size>policy.readers.maximumMemoryRecordBytes)continue;\n  const disk=fleetWorkerDiskV1(JSON.parse(readFileSync(file,"utf8")),nowMs);\n  if(disk!==null)rows.set(origin,disk);\n }catch{}\n return rows;\n}\n\n/** 🩺️ Workers: every origin of the fleet store judged by')
edit(R, 'const at=context.now(),hosts=await readFleetHostNamesV1(store,rows.map(row=>row.origin));', 'const at=context.now(),hosts=await readFleetHostNamesV1(store,rows.map(row=>row.origin)),disks=readFleetWorkerDisksV1(store,rows.map(row=>row.origin),at);')
edit(R, 'return {...row,hostName:hosts.get(row.origin)!,...mapping===undefined?{}:{mapping}};', 'return {...row,hostName:hosts.get(row.origin)!,...disks.has(row.origin)?{disk:disks.get(row.origin)!}:{},...mapping===undefined?{}:{mapping}};')
I = "🟦️.ts"
edit(I, 'import {validateJsonSchemaSubset}', 'import {formatDiskBytesV1} from "../../../../../../🔨️modules/🏃️process/🏗️build/💽️disk/🟦️.ts";\nimport {fleetWorkerDiskLevelV1,type FleetWorkerDiskV1} from "./💽️worker-disk/🟦️.ts";\nimport {validateJsonSchemaSubset}')
edit(I, 'hostName?:FleetWorkerHostNameV1|null}>;', 'hostName?:FleetWorkerHostNameV1|null;disk?:FleetWorkerDiskV1|null}>;')
edit(I, '  const host=worker.hostName;\n', '  const diskLevel=fleetWorkerDiskLevelV1(worker.disk);\n  if(diskLevel==="low"||diskLevel==="critical"){const disk=worker.disk!;say("worker-disk-low",diskLevel==="critical"?"alert":"warn",worker.origin,{origin:worker.origin,free:formatDiskBytesV1(disk.freeBytes),total:formatDiskBytesV1(disk.totalBytes),threshold:formatDiskBytesV1(diskLevel==="critical"?policy.findings.workerDiskCriticalBytes:policy.findings.workerDiskLowBytes),images:formatDiskBytesV1(disk.imagesBytes),tickets:formatDiskBytesV1(disk.ticketOutputBytes),largest:disk.largest===null?"-":`${disk.largest.name} ${formatDiskBytesV1(disk.largest.bytes)}`});}\n  const host=worker.hostName;\n')
edit(I, '||row.memory!==null&&!row.memory.absent&&row.memory.level!=="calm";', '||row.memory!==null&&!row.memory.absent&&row.memory.level!=="calm"||["low","critical"].includes(fleetWorkerDiskLevelV1(row.disk));')
edit(I, 'failed:row.recent===undefined||row.recent===null?null:row.recent.failed})),healthy', 'failed:row.recent===undefined||row.recent===null?null:row.recent.failed,...row.disk===undefined||row.disk===null?{}:{diskFreeBytes:row.disk.freeBytes}})),healthy')
edit(I, 'row.failed?say("summary.failed",{count:row.failed}):""]', 'row.failed?say("summary.failed",{count:row.failed}):"",row.diskFreeBytes===undefined?"":say("summary.disk",{free:formatDiskBytesV1(row.diskFreeBytes)})]')
edit(I, '  const treeText=(row:Row):string=>', '  const diskText=(row:Row):string=>{const disk=row.disk as FleetWorkerDiskV1|null|undefined,level=fleetWorkerDiskLevelV1(disk);return level==="unknown"?"":level==="stale"?say("workers.disk.stale",{age:duration(disk!.ageSeconds)}):say("workers.disk",{free:formatDiskBytesV1(disk!.freeBytes),total:formatDiskBytesV1(disk!.totalBytes),images:formatDiskBytesV1(disk!.imagesBytes),tickets:formatDiskBytesV1(disk!.ticketOutputBytes)});};\n  const treeText=(row:Row):string=>')
edit(I, 'host:hostText(row),refusal:', 'host:hostText(row),disk:diskText(row),refusal:')
