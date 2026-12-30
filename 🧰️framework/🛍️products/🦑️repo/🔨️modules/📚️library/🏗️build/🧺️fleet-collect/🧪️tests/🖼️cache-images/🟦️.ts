/** 🖼️ Contract: the signed `cache-images` class of `repo fleet collect` gives host blocks of the cache images back. It keeps everything while the host volume has its reserve (derived from the volume, so a 228 GiB worker is judged by its own disk), below it a run starts the worker's `repo cache gc` and answers what it gave back by its own count, with the change of the free space as a separate figure, a dry run starts nothing and answers the host bytes of the oversize images, a failed collection fails the class; the reserve equals an independent Python implementation of the machine rule.
 * @see ../../🖼️cache-images/🟦️.ts */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{FLEET_COLLECT_CLASSES_V1,FLEET_COLLECT_POLICY_V1 as P,createFleetCollectRequestV1}from"../../🟦️.ts";
import{NATIVE_IMAGE_SHARD_V1 as shardProtocol}from"../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts";
import{CACHE_IMAGE_POLICY_V1,cacheImageAttachedV1,cacheImageFailureV1,cacheImageHeldV1,cacheImageMissingBytesV1,cacheImageReserveBytesV1,collectCacheImagesV1,type CacheImagePortsV1}from"../../🖼️cache-images/🟦️.ts";
import{realFleetCollectorsV1}from"../../🔌️real/🟦️.ts";
import policy from"../../../../⚡️caching/💾️storage/🧾️ledger/🎚️machine/🔣️policy.json"with{type:"json"};

const GiB=2**30,signal=new AbortController().signal;
const ports=(volumes:readonly{freeBytes:number;totalBytes:number}[],code:number|null=0,oversize:readonly{partition:string;bytes:number}[]=[{partition:"rust",bytes:96*GiB},{partition:"dependencies",bytes:36*GiB}],remaining:readonly{partition:string;bytes:number}[]=[]):CacheImagePortsV1&{calls:{program:string;args:readonly string[];environment:NodeJS.ProcessEnv}[]}=>{
 const calls:{program:string;args:readonly string[];environment:NodeJS.ProcessEnv}[]=[];let at=0,asked=0;
 return{calls,volume:()=>volumes[Math.min(at++,volumes.length-1)]!,oversize:()=>asked++===0?oversize:remaining,repo:()=>"/bin/repo",start:async(program,args,environment)=>{calls.push({program,args,environment});return{code,tail:"collected"};}};
};
const run=(fake:CacheImagePortsV1,dryRun:boolean)=>{const lines:string[]=[];return collectCacheImagesV1("/w",fake,{dryRun,signal,report:line=>lines.push(line),environment:{PATH:"/x"}}).then(outcome=>({outcome,lines}));};

test("the class is requestable, routine, known to the worker and answers the declared arguments",()=>{
 expect(FLEET_COLLECT_CLASSES_V1).toContain("cache-images");
 expect((P.classes as readonly string[]).includes("cache-images")).toBe(true);
 expect(Object.keys(realFleetCollectorsV1({root:"/w",environment:{}}))).toContain("cache-images");
 expect(createFleetCollectRequestV1({requester:"g1-server",target:"g1-m02",classes:["cache-images"],dryRun:true,nowMs:1}).classes).toEqual(["cache-images"]);
 expect(P.cacheImages.arguments).toEqual(["cache","gc"]);
});

test("the reserve follows the volume: a 228 GiB disk keeps its share, a large one keeps the declared bound, equal to Python",()=>{
 const totals=[228.27*GiB,245107195904,512*GiB,2048*GiB].map(Math.floor);
 const model=`import json,sys
p=json.loads(sys.argv[1]);out=[]
for t in json.loads(sys.argv[2]):
    a=p["alignBytes"]
    floor=min(p["hostFreeFloorBytes"],max(a,(t*p["hostFreeFloorPercent"]//100//a)*a))
    reserve=max(floor,min(p["hostReserveBytes"],max(a,(t*p["hostReservePercent"]//100//a)*a)))
    h=json.loads(sys.argv[5]);shard=min(h['maximumBytes'],max(h['minimumBytes'],t*h['basisPoints']//10000))
    out.append(max(reserve,shard,min(int(sys.argv[3]),int(t*float(sys.argv[4])))))
print(json.dumps(out))`;
 const run=spawnSync("python3",["-I","-c",model,JSON.stringify(policy),JSON.stringify(totals),String(CACHE_IMAGE_POLICY_V1.floorBytes),String(CACHE_IMAGE_POLICY_V1.floorShareOfVolume),JSON.stringify(shardProtocol.volume.hostFloor)],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const expected=JSON.parse(run.stdout) as number[];
 totals.forEach((total,at)=>expect(cacheImageReserveBytesV1(total)).toBe(expected[at]!));
 expect(cacheImageReserveBytesV1(totals[0]!)).toBeGreaterThanOrEqual(24*GiB);
 expect(cacheImageReserveBytesV1(totals[0]!)).toBeLessThan(totals[0]!*(shardProtocol.volume.hostFloor.basisPoints/10000+0.01));
 expect(cacheImageReserveBytesV1(totals[3]!)).toBe(Math.max(policy.hostReserveBytes,shardProtocol.volume.hostFloor.maximumBytes));
});

test("a 228 GiB worker with 15 GiB free is below the scaled floor, so the collection starts",async()=>{
 const fake=ports([{freeBytes:15*GiB,totalBytes:Math.floor(228.27*GiB)},{freeBytes:60*GiB,totalBytes:Math.floor(228.27*GiB)}]),{outcome}=await run(fake,false);
 expect(fake.calls.length).toBeGreaterThan(0);expect(outcome.bytes).toBeGreaterThan(40*GiB);
 expect(cacheImageMissingBytesV1({freeBytes:15*GiB,totalBytes:Math.floor(228.27*GiB)})).toBeGreaterThan(7*GiB);
});

test("a host with its reserve free keeps everything and starts nothing",async()=>{
 const fake=ports([{freeBytes:60*GiB,totalBytes:228*GiB}]),{outcome}=await run(fake,false);
 expect(outcome).toEqual({bytes:0,kept:[{reason:"host-free-enough",count:1,bytes:0}]});expect(fake.calls).toHaveLength(0);
 expect(cacheImageMissingBytesV1({freeBytes:4.3*GiB,totalBytes:228*GiB})).toBeGreaterThan(15*GiB);
});

test("a host below its reserve runs the worker's own cache collection and answers what it gave back, the host figure apart",async()=>{
 const fake=ports([{freeBytes:4*GiB,totalBytes:228*GiB},{freeBytes:104*GiB,totalBytes:228*GiB}]),{outcome,lines}=await run(fake,false);
 expect(fake.calls).toHaveLength(1);expect(fake.calls[0]!.program).toBe("/bin/repo");expect(fake.calls[0]!.args).toEqual(P.cacheImages.arguments);
 expect(fake.calls[0]!.environment.SEMIO_WORKSPACE_ROOT).toBe("/w");expect(fake.calls[0]!.environment.PATH).toBe("/x");
 expect(outcome.bytes).toBe(132*GiB);expect(outcome.keptItems?.find(row=>row.reason==="host-free-measured")?.bytes).toBe(100*GiB);expect(outcome.items?.map(row=>row.path)).toEqual(["rust","dependencies"]);
 expect(lines.join("\n")).toContain("below its reserve");expect(lines.join("\n")).toContain("collected");
});

test("a collection that gains nothing keeps the oversize images as the reason; a failed one fails the class",async()=>{
 const stuck=await run(ports([{freeBytes:4*GiB,totalBytes:228*GiB}],0,[{partition:"rust",bytes:96*GiB},{partition:"dependencies",bytes:36*GiB}],[{partition:"rust",bytes:96*GiB},{partition:"dependencies",bytes:36*GiB}]),false);
 expect(stuck.outcome.bytes).toBe(0);expect(stuck.outcome.kept).toEqual([{reason:"oversize-image-remains",count:2,bytes:132*GiB}]);expect(stuck.outcome.items).toEqual([]);
 await expect(run(ports([{freeBytes:4*GiB,totalBytes:228*GiB}],1),false)).rejects.toThrow("cache collection ended with 1");
 await expect(collectCacheImagesV1("/w",{...ports([{freeBytes:4*GiB,totalBytes:228*GiB}]),repo:()=>undefined},{dryRun:false,signal,report:()=>{},environment:{}})).rejects.toThrow("repo");
 await expect(collectCacheImagesV1("/w",{...ports([]),volume:()=>null},{dryRun:true,signal,report:()=>{},environment:{}})).rejects.toThrow("volume");
});

test("a dry run starts nothing and answers the host bytes of the oversize images, largest first",async()=>{
 const fake=ports([{freeBytes:4*GiB,totalBytes:228*GiB}]),{outcome}=await run(fake,true);
 expect(fake.calls).toHaveLength(0);expect(outcome.bytes).toBe(132*GiB);expect(outcome.items).toEqual([{path:"rust",bytes:96*GiB,reason:"oversize-image"},{path:"dependencies",bytes:36*GiB,reason:"oversize-image"}]);
});

const HDIUTIL=`framework       : 1000
driver          : 1000
================================================
image-path      : /w/.cache/b/r/fixed.dmg
image-alias     : /w/.cache/b/r/fixed.dmg
/dev/disk7          \tGUID_partition_scheme\t
/dev/disk7s1        \tApple_APFS\t
/dev/disk8          \tEF57347C-0000-11AA-AA11-0030654\t/w/.cache/b/r/m
================================================
image-path      : /Users/x/other.dmg
/dev/disk9          \tGUID_partition_scheme\t
`,LSOF=`COMMAND   PID USER   FD   TYPE DEVICE   SIZE/OFF NLINK    NODE NAME
cargo   41 ueli    5u   REG  1,18 59055800320     0 7172 /w/.cache/b/r/s/ab/fixed.dmg
bun     42 ueli    7r   REG  1,18       4096     0 7173 /w/.cache/b/r/m/log.txt
`;
test("the evidence names attached and deleted-but-held images of the retired partitions, equal to Python",()=>{
 const directories={rust:"/w/.cache/b/r",dependencies:"/w/.cache/b/d"};
 expect(cacheImageAttachedV1(HDIUTIL,directories)).toEqual([{partition:"rust",kind:"attached",detail:"/w/.cache/b/r/fixed.dmg (/dev/disk7, /dev/disk8)"}]);
 expect(cacheImageHeldV1(LSOF,directories,"fixed.dmg")).toEqual([{partition:"rust",kind:"held",detail:"cargo 41 /w/.cache/b/r/s/ab/fixed.dmg"}]);
 const model=`import json,re,sys
a=json.loads(sys.argv[1]);out=[]
path=None;devs=[]
def close():
    global path,devs
    if path:
        for k,d in a["dirs"].items():
            if path.startswith(d+"/"): out.append(k+":attached:"+path+" ("+", ".join(devs)+")")
    path=None;devs=[]
for line in a["h"].split("\\n"):
    if line.startswith("===="): close(); continue
    m=re.match(r"^image-path\\s*:\\s*(.+)$",line)
    if m: path=m.group(1).strip(); continue
    m=re.match(r"^(/dev/disk\\d+)\\b",line)
    if m and path and m.group(1) not in devs: devs.append(m.group(1))
close()
for line in a["l"].split("\\n"):
    c=line.split()
    if len(c)<10 or not c[1].isdigit(): continue
    n=" ".join(c[9:])
    for k,d in a["dirs"].items():
        if n.startswith(d+"/") and "/fixed.dmg" in n: out.append(k+":held:"+c[0]+" "+c[1]+" "+n)
print(json.dumps(out))`;
 const run=spawnSync("python3",["-I","-c",model,JSON.stringify({dirs:directories,h:HDIUTIL,l:LSOF})],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const ours=[...cacheImageAttachedV1(HDIUTIL,directories),...cacheImageHeldV1(LSOF,directories,"fixed.dmg")].map(row=>`${row.partition}:${row.kind}:${row.detail}`);
 expect(JSON.parse(run.stdout)).toEqual(ours);
});

test("a retirement that gains nothing publishes the free space before and after and every image still attached or held",async()=>{
 const fake={...ports([{freeBytes:3*GiB,totalBytes:228*GiB},{freeBytes:3*GiB,totalBytes:228*GiB}],0,[{partition:"rust",bytes:52*GiB}],[{partition:"rust",bytes:52*GiB}]),start:async()=>({code:0,tail:"Oversize image rust kept (busy): it retires at the next quiescent moment / Image rust über dem Limit behalten"}),holders:()=>[{partition:"rust",kind:"held" as const,detail:"cargo 41 /w/.cache/b/r/fixed.dmg"}]},{outcome,lines}=await run(fake,false);
 expect(outcome.keptItems?.map(row=>row.reason)).toEqual(["host-free-measured","oversize-image-remains","retirement-deferred","retired-image-held"]);expect(outcome.keptItems![2]!.path).toBe("Oversize image rust kept (busy): it retires at the next quiescent moment");
 expect(outcome.keptItems![0]!.path).toContain(`${3*GiB} -> ${3*GiB} bytes`);
 expect(outcome.keptItems![3]).toEqual({path:"rust: cargo 41 /w/.cache/b/r/fixed.dmg",bytes:52*GiB,reason:"retired-image-held"});
 expect(outcome.kept?.map(row=>row.reason)).toEqual(["oversize-image-remains","retired-image-held"]);
 expect(lines.join("\n")).toContain("3 GiB");expect(lines.join("\n")).toContain("1 retired image");expect(lines.join("\n")).toContain("retired -;");
});

test("the sweep of the gc is published: detached and kept orphan images are rows of their own, and a live attached image is not called retired",async()=>{
 const tail=["Detached the orphan image /w/.cache/b/p/old/fixed.dmg (/dev/disk31) politely: its file is gone, so its host blocks are free again / Verwaistes Image abgehängt","Orphan image /w/.cache/b/g/fixed.dmg (/dev/disk9) kept (held): its file is gone but it stays attached / behalten"].join("\n");
 const fake={...ports([{freeBytes:3*GiB,totalBytes:228*GiB},{freeBytes:9*GiB,totalBytes:228*GiB}],0,[{partition:"rust",bytes:52*GiB}],[{partition:"rust",bytes:52*GiB}]),start:async()=>({code:0,tail}),exists:(path:string)=>path==="/w/.cache/b/r/fixed.dmg",holders:()=>[{partition:"rust",kind:"attached" as const,detail:"/w/.cache/b/r/fixed.dmg (/dev/disk6)"},{partition:"rust",kind:"attached" as const,detail:"/w/.cache/b/r/gone.dmg (/dev/disk7)"}]},{outcome}=await run(fake,false);
 const rows=outcome.keptItems!.map(row=>row.reason);
 expect(rows.filter(reason=>reason==="orphan-image-detached")).toHaveLength(1);expect(rows.filter(reason=>reason==="orphan-image-kept")).toHaveLength(1);
 expect(outcome.keptItems!.filter(row=>row.reason==="retired-image-attached").map(row=>row.path)).toEqual(["rust: /w/.cache/b/r/gone.dmg (/dev/disk7)"]);
 expect(outcome.bytes).toBe(0);expect(outcome.keptItems!.find(row=>row.reason==="host-free-measured")!.bytes).toBe(6*GiB);
});

test("the removal of an orphan state root and the one kept are rows of their own",async()=>{
 const tail=["Removed the orphan state root /h/state/3f08bbea (4 images detached, no write for more than a day) / Verwaistes Zustandsverzeichnis entfernt","Orphan state root /h/state/bbbbbbbb kept (referenced) / behalten"].join("\n");
 const fake={...ports([{freeBytes:3*GiB,totalBytes:228*GiB},{freeBytes:30*GiB,totalBytes:228*GiB}],0,[{partition:"rust",bytes:52*GiB}],[{partition:"rust",bytes:52*GiB}]),start:async()=>({code:0,tail})},{outcome}=await run(fake,false);
 expect(outcome.keptItems!.filter(row=>row.reason==="orphan-state-root-removed")).toHaveLength(1);expect(outcome.keptItems!.filter(row=>row.reason==="orphan-state-root-kept")).toHaveLength(1);expect(outcome.bytes).toBe(0);expect(outcome.keptItems!.find(row=>row.reason==="host-free-measured")!.bytes).toBe(27*GiB);
});

test("a failed collection names its cause and not only the folder of the run wrapper",async()=>{
 const tail=["[implementation] promoting","RepoError: invalid build.host-capacity.disk-watermark-policy-invalid {\"detail\":\"/admission/hostEmergencyBytes is not allowed\"}","","Run 20261218T125916437Z-2245101-6dp3f3 ended with exit code 1: output and log in /home/deck/semio/.cache/f/runs/x / Lauf x endete mit Exit-Code 1: Ausgabe und Protokoll in /home/deck/semio/.cache/f/runs/x"].join("\n");
 expect(cacheImageFailureV1(tail)).toBe("[implementation] promoting | RepoError: invalid build.host-capacity.disk-watermark-policy-invalid {\"detail\":\"/admission/hostEmergencyBytes is not allowed\"}");
 expect(cacheImageFailureV1("")).toBe("");
 const failing={...ports([{freeBytes:4*GiB,totalBytes:228*GiB}],1),start:async()=>({code:1,tail})};
 await expect(run(failing,false)).rejects.toThrow("hostEmergencyBytes is not allowed");
});
