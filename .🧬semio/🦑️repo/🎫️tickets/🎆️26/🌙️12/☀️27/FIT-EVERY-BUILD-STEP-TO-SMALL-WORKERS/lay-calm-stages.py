"""🌡️ Lays two stages from live's text, each exact replacement once: `the-worker-status-asks-the-kernel-once-stage` (no `ps` per agent row) and `a-crowded-machine-drops-its-pool-children-stage`. usage, from the checkout root: python3 -I lay-calm-stages.py"""
import hashlib,json,os,shutil,sys
W="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status/";P="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🏊️pool/"
def lay(NAME,title,edits,new,appended={}):
    S=os.path.expanduser("~/.local/share/semio/"+NAME);bases={}
    if os.path.exists(S):
        if json.load(open(S+"/stage.json"))["id"]!=NAME:sys.exit("other stage")
        shutil.rmtree(S)
    os.makedirs(S+"/base")
    def write(path,text):os.makedirs(os.path.dirname(S+"/tree/"+path),exist_ok=True);open(S+"/tree/"+path,"w",encoding="utf8").write(text)
    for path,pairs in edits.items():
        raw=open(path,"rb").read();text=raw.decode()
        for old,n in pairs:
            if text.count(old)!=1:sys.exit(f"{path}: {text.count(old)} matches for {old[:80]!r}")
            text=text.replace(old,n)
        text=text.rstrip("\n")+"\n"+appended[path] if path in appended else text
        if path.endswith(".json"):json.loads(text)
        bases[path]=hashlib.sha256(raw).hexdigest();open(S+"/base/"+bases[path],"wb").write(raw);write(path,text)
    for path,text in new.items():
        if os.path.exists(path):sys.exit("exists on live: "+path)
        bases[path]=None;write(path,text)
    json.dump({"version":1,"id":NAME,"lane":"agent","title":title,"bases":bases,"deletes":[]},open(S+"/stage.json","w"),ensure_ascii=False,indent=1);print(S,len(bases))
live=open(W+"🟨️status.mjs",encoding="utf8").read();first=live.index("/** 💓️ Whether the process `pid` lives");last=live.index("\n}\n",first)+3
ALIVE='const laterProcesses=new Set(),LATER_MAXIMUM=4096;\n/** 💓️ Whether the process `pid` lives and was started no later than `atMs` (a reused pid of a later process is not the command that started then). The kernel tells the start where it can; only where it does not (another account\'s process) the process table is asked. A number that was read as belonging to a later process never returns to the command, so that answer is kept; a look that read no start (`ps` timed out or said nothing) is not kept, and the next one decides.\n * @see ./🧪️process-alive.json */\nexport function processAliveV1(pid,atMs,platform=process.platform,nowMs=Date.now(),{start=readDarwinProcessStartV1,table=spawnSync,later=laterProcesses}={}){\n const key=pid+":"+atMs;\n if(later.has(key))return false;\n try{process.kill(pid,0);}catch(error){if(error?.code!=="EPERM")return false;}\n if(platform==="win32")return true;\n const judge=startMs=>{\n  if(startMs<=atMs+1000)return true;\n  if(later.size>=LATER_MAXIMUM)later.clear();\n  later.add(key);\n  return false;\n };\n const startMs=start(pid,platform);\n if(startMs!==undefined)return judge(startMs);\n const out=table("ps",["-o","etime=","-p",String(pid)],{encoding:"utf8",timeout:2000});\n const match=/^\\s*(?:(\\d+)-)?(?:(\\d+):)?(\\d+):(\\d+)\\s*$/u.exec(out.stdout??"");\n if(match===null)return out.status===0;\n return judge(nowMs-(((Number(match[1]??0)*24+Number(match[2]??0))*60+Number(match[3]))*60+Number(match[4]))*1000);\n}\n'
TEST='/** 💓️ Contract: whether a recorded command still runs is asked of the kernel, and of the process table only for a process the kernel does not name; a start that was read as later is not asked again, a look that failed is. Compared with `ps` for a real process.\n * @see ./🟨️status.mjs\n * @see ./🧪️process-alive.json */\nimport {expect, test} from "bun:test";\nimport {spawnSync} from "node:child_process";\nimport {processAliveV1} from "./🟨️status.mjs";\nimport rows from "./🧪️process-alive.json" with {type: "json"};\n\ntest("every case is judged as declared, look by look, with the questions to the table it may cost", () => {\n  if (process.platform === "win32") return;\n  for (const row of rows) {\n    const answers = [...row.table], later = new Set<string>();\n    let asked = 0;\n    const look = () => processAliveV1(process.pid, row.atMs, process.platform, 101_000, {later, start: () => row.start ?? undefined, table: () => { asked++; return answers.shift()!; }});\n    expect([row.id, row.alive.map(look), asked]).toEqual([row.id, row.alive, row.asked]);\n  }\n});\n\ntest("the kernel and ps agree on a process of this account, and one that ended is not alive", () => {\n  if (process.platform === "win32") return;\n  const now = Date.now(), table = spawnSync("ps", ["-o", "etime=", "-p", String(process.pid)], {encoding: "utf8"});\n  expect(table.status).toBe(0);\n  for (const atMs of [now, now - 86_400_000]) expect(processAliveV1(process.pid, atMs)).toBe(processAliveV1(process.pid, atMs, process.platform, now, {later: new Set(), start: () => undefined, table: () => table}));\n  expect(processAliveV1(spawnSync("true").pid!, 1)).toBe(false);\n});\n'
def case(i,start,atMs,table,alive,asked):return {"id":i,"start":start,"atMs":atMs,"table":[{"status":s,"stdout":o} for s,o in table],"alive":alive,"asked":asked}
lay("the-worker-status-asks-the-kernel-once-stage","The worker status reads the start of a process from the kernel and keeps only an answer it has read",{W+"🟨️status.mjs":[
('import {readTopologyV1} from "./🟨️topology.mjs";\n','import {readDarwinProcessStartV1} from "../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";\nimport {readTopologyV1} from "./🟨️topology.mjs";\n'),(live[first:last],ALIVE)],
W+"🟨️status.d.mts":[('export function processAliveV1(pid: number, atMs: number, platform?: string, nowMs?: number): boolean;','export function processAliveV1(pid: number, atMs: number, platform?: string, nowMs?: number, ports?: Readonly<{start?: (pid: number, platform: NodeJS.Platform) => number | undefined; table?: (program: string, args: readonly string[], options: object) => Readonly<{status: number | null; stdout: string}>; later?: Set<string>}>): boolean;')]},
{W+"🧪️process-alive.json":json.dumps([case("the kernel names the start, before the command",1000,5000,[],[True,True],0),case("the kernel names a later process with this number",9000,5000,[],[False,False],0),case("another account's process, started before",None,5000,[(0,"  01:40\n"),(0,"  01:40\n")],[True,True],2),case("another account's process, started later, is asked once",None,5000,[(0,"  00:01\n")],[False,False],1),case("ps timed out, then names a start before the command",None,5000,[(None,""),(0,"  01:40\n")],[False,True],2),case("ps said nothing, then names a start before the command",None,5000,[(1,""),(0,"  01:40\n")],[False,True],2)],indent=1)+"\n",W+"🧪️process-alive.test.ts":TEST})
raw=open(P+"🧪️tests/🔣️.json").read();end=raw.rstrip();assert end.endswith("}")
crowd=[{"name":"a calm machine pulls","load":19.9,"cores":10,"policy":{"crowdedLoadPerCore":2},"crowded":False},{"name":"a crowded machine drops its children","load":20.1,"cores":10,"policy":{"crowdedLoadPerCore":2},"crowded":True},{"name":"a policy without the figure crowds nobody","load":500,"cores":10,"policy":{},"crowded":False}]
D='"description": "EN: Above this load of the last five minutes for each core the pool runs no child at all, also none that runs already: on a crowded machine a child is slow itself and takes the time of people and of the sync. DE: Über dieser Last der letzten fünf Minuten je Kern läuft kein Kindprozess des Pools, auch kein schon laufender: Auf einer vollen Maschine ist er selbst langsam und nimmt Menschen und der Synchronisierung die Zeit."'
lay("a-crowded-machine-drops-its-pool-children-stage","Above two waiting programs per core the owner pool runs no child",{P+"🧬️schema/🔣️.json":[
('    "restingOrigins"\n   ],','    "restingOrigins",\n    "crowdedLoadPerCore"\n   ],'),
('   "properties": {\n    "unmeasured','   "properties": {\n    "crowdedLoadPerCore": {\n     "type": "number",\n     "minimum": 0,\n     '+D+'\n    },\n    "unmeasured'),
('  "minimumFreeDiskBytes": 10737418240,\n','  "minimumFreeDiskBytes": 10737418240,\n  "crowdedLoadPerCore": 2,\n')],
P+"🟦️.ts":[('import{cpus,hostname}from"node:os";','import{cpus,hostname,loadavg}from"node:os";'),
('/** ⏸️ The target of the owner pool:','/** 🚋️ Whether the machine is too crowded for any child by its load of the last five minutes; a policy without the figure crowds nobody, as above.\n * @see ./🧬️schema/🔣️.json */\nexport const ownerPoolCrowdedV1=(load:number,cores:number,policy:Readonly<{crowdedLoadPerCore?:number}>=poolSchema.policy):boolean=>load/Math.max(1,cores)>(policy.crowdedLoadPerCore??Infinity);\n\n/** ⏸️ The target of the owner pool:'),
('ports:Readonly<{run?:typeof runOwnerPoolV1;host?:()=>string;','ports:Readonly<{run?:typeof runOwnerPoolV1;load?:()=>number;host?:()=>string;'),
('  const now=cpus(),idleCores=','  if(ownerPoolCrowdedV1((ports.load??(()=>loadavg()[1]??0))(),cpus().length))return Object.freeze<OwnerPoolTargetV1>({children:0,reason:"yielding"});\n  const now=cpus(),idleCores=')],
P+"🧪️tests/🟦️.ts":[('import{ownerPoolRestsV1,runPool}from"../🟦️.ts";','import{ownerPoolCrowdedV1,ownerPoolRestsV1,runPool}from"../🟦️.ts";')],
P+"🧪️tests/🔣️.json":[(end,end[:-1].rstrip()+',\n  "crowded": '+json.dumps(crowd,indent=2).replace("\n","\n  ")+"\n}")]},{},{P+"🧪️tests/🟦️.ts":'''
for(const item of fixture.crowded)test(item.name,()=>{expect(ownerPoolCrowdedV1(item.load,item.cores,item.policy)).toBe(item.crowded);});

test("a crowded machine keeps no child, also not the ones it has",async()=>{
 const root=mkdtempSync(join(tmpdir(),"pool-sidecar-")),targets:unknown[]=[];scratch.push(root);
 const context={root,environment:{SEMIO_FLEET_ORIGIN:fixture.cases[0]!.origin,SEMIO_OWNER_POOL:"off"},signal:new AbortController().signal,write:()=>{}};
 await runPool(context as never,{host:()=>fixture.host,load:()=>1e6,run:async options=>{targets.push(await(options as {capacity(input:unknown):Promise<unknown>}).capacity({children:5,childMegabytes:800}));}});
 expect(targets).toEqual([{children:0,reason:"yielding"}]);
});
'''})
