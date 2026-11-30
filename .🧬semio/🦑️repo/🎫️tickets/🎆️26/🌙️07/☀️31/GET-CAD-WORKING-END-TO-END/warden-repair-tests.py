"""Updates the pinned expectations of the existing warden tests for the repaired law (one-off, kept as the record of the change)."""
import glob
import re

HOST = glob.glob("/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity")[0]
TESTS = HOST + "/🛡️warden/🧪️tests"


def patch(path, edits):
    text = open(path, encoding="utf-8").read()
    for old, new, *count in edits:
        want = count[0] if count else 1
        found = text.count(old)
        assert found == want, (path[-40:], found, want, old[:110])
        text = text.replace(old, new)
    open(path, "w", encoding="utf-8").write(text)


MAIN = TESTS + "/🟦️.ts"
text = open(MAIN, encoding="utf-8").read()

patch(MAIN, [
    ('["remote-unit","local-unit","pool-child","farm-worker","warm-deriver","heavy-question","browser","headless-browser","test","vitest-worker","test-binary","foreign-git-read","slice-worker","cargo","stage"]',
     '["remote-unit","local-unit","linker","pool-child","farm-worker","warm-deriver","heavy-question","browser","headless-browser","vite","tsc","wasm-tool","test","vitest","vitest-worker","bun-eval","test-binary","foreign-git-read","slice-worker","cargo","stage"]'),
    ('expect(kinds.map(kind=>kind.rank)).toEqual([10,20,25,30,35,40,45,46,50,52,55,56,60,65,90]);',
     'expect(kinds.map(kind=>kind.rank)).toEqual([10,20,22,25,30,35,40,45,46,47,48,49,50,51,52,53,55,56,60,65,90]);'),
    ('expect(capped).toEqual({"remote-unit":10240,"local-unit":10240,"pool-child":6144,"farm-worker":4096,"warm-deriver":6144,"heavy-question":8192,browser:4096,"headless-browser":4096,test:8192,"vitest-worker":8192,"test-binary":8192,"foreign-git-read":1536,"slice-worker":6144});',
     'expect(capped).toEqual({"remote-unit":10240,"local-unit":10240,linker:8192,"pool-child":6144,"farm-worker":4096,"warm-deriver":6144,"heavy-question":8192,browser:4096,"headless-browser":4096,vite:4096,tsc:6144,"wasm-tool":6144,test:8192,vitest:8192,"vitest-worker":8192,"bun-eval":3072,"test-binary":8192,"foreign-git-read":1536,"slice-worker":6144});\n'
     ' const shares=Object.fromEntries(kinds.filter(kind=>"capBasisPoints" in kind).map(kind=>[kind.name,(kind as {capBasisPoints:number}).capBasisPoints]));\n'
     ' expect(shares,"every capped kind except the foreign git read is bounded by a share of the physical memory").toEqual({"remote-unit":5000,"local-unit":5000,linker:3500,"pool-child":3000,"farm-worker":2000,"warm-deriver":3000,"heavy-question":3500,browser:2200,"headless-browser":2200,vite:2000,tsc:2500,"wasm-tool":3000,test:4000,vitest:3000,"vitest-worker":3000,"bun-eval":1500,"test-binary":4000,"slice-worker":2500});\n'
     ' expect(Math.floor(16384*shares["slice-worker"]!/10000),"a slice worker may hold at most 4096 MB of a 16 GB host, no longer 6144 MB").toBe(4096);\n'
     ' expect(Object.fromEntries(kinds.filter(kind=>"admission" in kind).map(kind=>[kind.name,(kind as {admission:number}).admission])),"the roots of heavy trees ask the capacity gate for their megabytes").toEqual({browser:1536,"headless-browser":1536,vite:1024,tsc:2048,"wasm-tool":1024,test:1024,vitest:2048,"bun-eval":512,"test-binary":1024,cargo:1536});\n'
     ' expect(kinds.filter(kind=>"standalone" in kind).map(kind=>kind.name)).toEqual(["linker"]);\n'
     ' expect(kinds.filter(kind=>"adopts" in kind).map(kind=>kind.name)).toEqual(["cargo"]);'),
    ('swapRoomMaximumBasisPoints:5000,headroomGuardBasisPoints:2500,', 'swapRoomMaximumBasisPoints:600,swapRoomMaximumMegabytes:1024,swapGrowthGuardMegabytesPerMinute:256,swapGrowthWindowSeconds:60,victimMinimumMegabytes:64,suspendFootprintMaximumMegabytes:1024,unadmittedClaimSeconds:20,respawnHoldMaximumSeconds:120,headroomGuardBasisPoints:2100,'),
    ('''const quickPolicy:HostWardenPolicyV1={...HOST_WARDEN_POLICY_V1,calmMilliseconds:1,tightMilliseconds:1};''',
     '''const quickPolicy:HostWardenPolicyV1={...HOST_WARDEN_POLICY_V1,calmMilliseconds:1,tightMilliseconds:1,victimMinimumMegabytes:0};'''),
    ('''const hog=(tag:string)=>`const buffer=Buffer.alloc(40*1048576,1);setInterval(()=>{buffer[0]=1;},1000);/*warden-test-${token}-${tag}*/`;''',
     '''const hog=(tag:string,megabytes:number)=>`const buffer=Buffer.alloc(${megabytes}*1048576,1);setInterval(()=>{buffer[0]=1;},1000);/*warden-test-${token}-${tag}*/`;'''),
    ('''const startChild=(tag:string)=>{const child=Bun.spawn([process.execPath,"-e",hog(tag)],''', '''const startChild=(tag:string,megabytes:number=40)=>{const child=Bun.spawn([process.execPath,"-e",hog(tag,megabytes)],'''),
    # victim choice
    (''' const running=subjects.map(subject=>subject.suspended?{...subject,suspended:false,suspendedSeconds:0}:subject);
 expect(decideHostWardenV1(HOST_WARDEN_POLICY_V1,mutable<HostWardenHostV1>(row.host),running,mutable(row.previous)).actions.every(action=>action.action==="suspend"),"while suspension can still recover, nothing is cancelled").toBe(true);''',
     ''' const running=subjects.map(subject=>subject.suspended?{...subject,suspended:false,suspendedSeconds:0}:subject);
 const unpaused=decideHostWardenV1(HOST_WARDEN_POLICY_V1,mutable<HostWardenHostV1>(row.host),running,mutable(row.previous)).actions;
 expect(unpaused.every(action=>action.action==="cancel"),"danger never suspends: pausing a large consumer frees nothing").toBe(true);
 expect(unpaused.some(action=>action.id===small.id),"the small young step is still no victim").toBe(false);'''),
    ('''test("victim choice: with every pausable subject suspended past the pause deadline the danger cancel takes the large process, never the small young cargo step",''',
     '''test("victim choice: the danger cancel takes the large process by the memory its end frees, never the small young cargo step, with or without a pause before",'''),
    ('for(const key of["suspend.guard","suspend.danger","cancel.danger","cancel.overdue","resume.overdue","resume.calm","cancel.cap"])',
     'for(const key of["suspend.guard","cancel.danger","cancel.overdue","resume.overdue","resume.calm","cancel.cap","cancel.unadmitted"])'),
    (''' expect([...levels].sort()).toEqual(["calm","danger","guard"]);
});''', ''' expect([...levels].sort()).toEqual(["calm","danger","guard"]);
 expect(seen.has("suspend.danger"),"danger never suspends").toBe(false);
});'''),
    # mounted 1
    (''' const base=fresh(),directory=join(base,"warden"),written:string[]=[],c=startChild("c");await Bun.sleep(1300);const b=startChild("b");await Bun.sleep(1300);const a=startChild("a"),gone=(state:string)=>state===""||state.startsWith("Z");''',
     ''' const base=fresh(),directory=join(base,"warden"),written:string[]=[],c=startChild("c",160);await Bun.sleep(1300);const b=startChild("b",100);await Bun.sleep(1300);const a=startChild("a",40),gone=(state:string)=>state===""||state.startsWith("Z");'''),
    (''' const phases=[host(3000),host(515),host(3000),host(3000),host(3000),host(505,"critical"),host(505,"critical"),host(3000)];''',
     ''' const phases=[host(3000),host(515),host(3000),host(3000),host(3000),host(505,"critical"),host(3000),host(3000)];'''),
    (''' const result=await runHostWardenLoopV1({ports,policy:{...quickPolicy,guardMinimumMegabytes:520,pauseDeadlineSeconds:0},tables:testTables,within:process.pid,maxTicks:8,code:"mounted"});''',
     ''' const result=await runHostWardenLoopV1({ports,policy:{...quickPolicy,guardMinimumMegabytes:520},tables:testTables,within:process.pid,maxTicks:8,code:"mounted"});'''),
    (''' expect(states[6]!.a.startsWith("T"),"danger: the cheapest subject is paused first, not killed").toBe(true);
 expect(gone(states[6]!.a)).toBe(false);
 expect(gone(states[7]!.a),"danger that pausing did not relieve: the paused subject is cancelled").toBe(true);
 expect(states[8]!.c.startsWith("T")).toBe(false);
 expect(second.reason,"a second warden of the directory refuses the lock").toBe("locked");
 expect(stateOf(b.pid).startsWith("T"),"leaving resumes what this run suspended").toBe(false);
 expect(stateOf(b.pid)).not.toBe("");
 const records=readdirSync(join(directory,"cancelled")).filter(name=>name.startsWith(`${a.pid}.`));
 expect(records).toHaveLength(1);
 const cancel=JSON.parse(readFileSync(join(directory,"cancelled",records[0]!),"utf8"));
 expect(requireHostWardenV1("Cancel",cancel)).toMatchObject({pid:a.pid,kind:"cheap",reason:"danger"});
 expect(cancel.megabytes).toBeGreaterThan(3);
 expect(readHostWardenCancelV1(a.pid,base)).toMatchObject({pid:a.pid,kind:"cheap",reason:"danger"});
 expect(readHostWardenCancelV1(b.pid,base)).toBeNull();
 const lines=readFileSync(join(directory,"alarms.jsonl"),"utf8").trim().split("\\n").map(line=>JSON.parse(line));
 expect(lines.map(line=>`${line.action}.${line.kind}.${line.reason}`)).toEqual(["suspend.cheap.guard","resume.cheap.calm","suspend.cheap.danger","cancel.cheap.danger","suspend.middle.danger"]);
 for(const line of lines){expect(requireHostWardenV1("Alarm",line)).toBeTruthy();expect(line.observed).toBe(false);expect(line.text.en).toContain(`pid ${line.pid}`);expect(line.text.de).toContain(`pid ${line.pid}`);expect(line.megabytes).toBeGreaterThan(3);}
 expect(written.filter(line=>line.startsWith("[warden] suspended cheap")).length).toBe(2);
 expect(written.filter(line=>line.startsWith("[Wächter] angehalten cheap")).length).toBe(2);''',
     ''' expect(states[6]!.a.startsWith("T"),"critical: nothing is paused").toBe(false);
 expect(gone(states[6]!.c),"critical: the largest consumer is ended at once, not paused").toBe(true);
 expect(gone(states[6]!.b),"critical: the second largest is ended in the same tick (two cancels per tick)").toBe(true);
 expect(gone(states[6]!.a),"the smallest consumer is spared while the largest ones cover the deficit order").toBe(false);
 expect(gone(states[8]!.a)).toBe(false);
 expect(second.reason,"a second warden of the directory refuses the lock").toBe("locked");
 expect(stateOf(a.pid).startsWith("T"),"leaving resumes what this run suspended").toBe(false);
 expect(stateOf(a.pid)).not.toBe("");
 const records=readdirSync(join(directory,"cancelled")).filter(name=>name.startsWith(`${c.pid}.`));
 expect(records).toHaveLength(1);
 const cancel=JSON.parse(readFileSync(join(directory,"cancelled",records[0]!),"utf8"));
 expect(requireHostWardenV1("Cancel",cancel)).toMatchObject({pid:c.pid,kind:"dear",reason:"danger"});
 expect(cancel.megabytes).toBeGreaterThan(100);
 expect(readHostWardenCancelV1(c.pid,base)).toMatchObject({pid:c.pid,kind:"dear",reason:"danger"});
 expect(readHostWardenCancelV1(a.pid,base)).toBeNull();
 const lines=readFileSync(join(directory,"alarms.jsonl"),"utf8").trim().split("\\n").map(line=>JSON.parse(line));
 expect(lines.map(line=>`${line.action}.${line.kind}.${line.reason}`)).toEqual(["suspend.cheap.guard","resume.cheap.calm","cancel.dear.danger","cancel.middle.danger"]);
 for(const line of lines){expect(requireHostWardenV1("Alarm",line)).toBeTruthy();expect(line.observed).toBe(false);expect(line.text.en).toContain(`pid ${line.pid}`);expect(line.text.de).toContain(`pid ${line.pid}`);expect(line.megabytes).toBeGreaterThan(3);}
 expect(written.filter(line=>line.startsWith("[warden] suspended cheap")).length).toBe(1);
 expect(written.filter(line=>line.startsWith("[Wächter] angehalten cheap")).length).toBe(1);'''),
    ('''counters:{suspended:3,resumed:1,cancelled:1,ticks:8},suspended:[]});
 expect(state.subjects.byKind.dear.count).toBe(1);
 expect(state.lastAlarms).toHaveLength(5);''', '''counters:{suspended:1,resumed:1,cancelled:2,ticks:8},suspended:[]});
 expect(state.subjects.byKind.cheap.count).toBe(1);
 expect(state.lastAlarms).toHaveLength(4);'''),
    # observe
    (''' const directory=fresh(),written:string[]=[],h=startChild("c");await Bun.sleep(1300);const g=startChild("b");await Bun.sleep(1300);const f=startChild("a");''',
     ''' const directory=fresh(),written:string[]=[],h=startChild("c",160);await Bun.sleep(1300);const g=startChild("b",100);await Bun.sleep(1300);const f=startChild("a",40);'''),
    (''' expect(lines.map(line=>`${line.action}.${line.kind}`),"three identical ticks announce each decision once").toEqual(["suspend.cheap","suspend.middle"]);''',
     ''' expect(lines.map(line=>`${line.action}.${line.kind}`),"three identical ticks announce each decision once").toEqual(["cancel.dear","cancel.middle"]);'''),
    # identity facts
    (''' expect(find("identity: the rustc, cargo and Homebrew")).toEqual([]);''', ''' expect(find("identity: the rustc, cargo and Homebrew").map(subject=>[subject.pid,subject.kind]),"the tools of the user are none, a cargo test executable of any target directory is").toEqual([[33,"test-binary"]]);'''),
    (''' expect(find("identity anchors")).toEqual([]);''', ''' expect(find("identity anchors").map(subject=>[subject.pid,subject.kind]),"without a known workspace the anchored identities are inactive, the test executable of any target directory is not").toEqual([[31,"test-binary"]]);'''),
])

text = open(MAIN, encoding="utf-8").read()
# headroom law and alarm numbers
text = text.replace(''' const room=(over:Partial<HostWardenHostV1>)=>headroomHostWardenV1(HOST_WARDEN_POLICY_V1,{...base,...over});
 expect(room({})).toEqual({swapRoomMegabytes:1000,headroomMegabytes:4000,headroomGuardMegabytes:4096,headroomDangerMegabytes:2048});''',
                    ''' const room=(over:Partial<HostWardenHostV1>)=>headroomHostWardenV1(OLD_ROOM,{...base,...over}),bounded=(over:Partial<HostWardenHostV1>)=>headroomHostWardenV1(HOST_WARDEN_POLICY_V1,{...base,...over});
 expect(bounded({}),"the shipped swap room is bounded to 600 basis points (983 MB of 16 GB), never the free disk or free swap alone").toEqual({swapRoomMegabytes:983,headroomMegabytes:3983,headroomGuardMegabytes:3440,headroomDangerMegabytes:2048});
 expect(bounded({swapFreeMegabytes:8192,swapVolumeFreeMegabytes:80000}).swapRoomMegabytes,"the recorded 15:16 sample: 8192 MB free swap on a roomy disk is no room").toBe(983);
 expect(headroomHostWardenV1(HOST_WARDEN_POLICY_V1,{...base,totalMegabytes:131072,swapFreeMegabytes:20000,swapVolumeFreeMegabytes:900000}).swapRoomMegabytes,"the absolute bound holds on a big host").toBe(1024);
 expect(room({})).toEqual({swapRoomMegabytes:1000,headroomMegabytes:4000,headroomGuardMegabytes:3440,headroomDangerMegabytes:2048});''')
text = text.replace('''test("the headroom law: available memory plus the swap room, bounded by the free disk of the swap volume minus the reserve and by the share of the physical memory",()=>{''',
                    '''const OLD_ROOM:HostWardenPolicyV1={...HOST_WARDEN_POLICY_V1,swapRoomMaximumBasisPoints:5000,swapRoomMaximumMegabytes:1048576,headroomGuardBasisPoints:2500};
test("the headroom law: available memory plus the swap room, bounded by the free disk of the swap volume minus the reserve, by a share of the physical memory and by an absolute maximum (the arithmetic is checked with the bounds of the law before the repair, the shipped bounds are pinned beside it)",()=>{''')
text = text.replace(''' const level=(over:Partial<HostWardenHostV1>)=>decideHostWardenV1(HOST_WARDEN_POLICY_V1,{...base,...over},[],{level:"calm",calmTicks:0});
 expect(level({}).level,"available above the guard line, headroom below its line: the old law said calm").toBe("guard");
 expect(level({swapVolumeFreeMegabytes:61000}).level).toBe("calm");
 expect(level({availableMegabytes:1900,swapFreeMegabytes:0,swapVolumeFreeMegabytes:0}).level).toBe("danger");
 expect(level({swapFreeMegabytes:null}).level,"a host without swap keeps the available-memory law").toBe("calm");
 expect(level({}).swapRoomMegabytes).toBe(1000);''',
                    ''' const level=(over:Partial<HostWardenHostV1>)=>decideHostWardenV1(OLD_ROOM,{...base,...over},[],{level:"calm",calmTicks:0});
 expect(level({}).level,"available above the guard line, headroom below its line: the old law said calm").toBe("guard");
 expect(level({swapVolumeFreeMegabytes:61000}).level).toBe("calm");
 expect(level({availableMegabytes:1900,swapFreeMegabytes:0,swapVolumeFreeMegabytes:0}).level).toBe("danger");
 expect(level({swapFreeMegabytes:null}).level,"a host without swap keeps the available-memory law").toBe("calm");
 expect(level({}).swapRoomMegabytes).toBe(1000);
 expect(decideHostWardenV1(HOST_WARDEN_POLICY_V1,{...base,swapVolumeFreeMegabytes:61000},[],{level:"calm",calmTicks:0}).level,"with the shipped bound a roomy disk adds 983 MB at most: 3000 MB available reads a headroom of 3983 MB, above its 3440 MB line").toBe("calm");
 expect(decideHostWardenV1(HOST_WARDEN_POLICY_V1,{...base,availableMegabytes:2400,swapFreeMegabytes:8192,swapVolumeFreeMegabytes:80000},[],{level:"calm",calmTicks:0}),"2400 MB available with 8 GB of free swap is tight, not calm").toMatchObject({level:"guard",trigger:"headroom",headroomMegabytes:3383});''')
text = text.replace(''' const host:HostWardenHostV1={totalMegabytes:16384,availableMegabytes:3000,swapUsedMegabytes:800,swapOutMegabytesPerSecond:0,compressedMegabytes:null,pressure:"normal",swapFreeMegabytes:1000,swapVolumeFreeMegabytes:1500};
 const decision=decideHostWardenV1(HOST_WARDEN_POLICY_V1,host,[],{level:"calm",calmTicks:0});''',
                    ''' const host:HostWardenHostV1={totalMegabytes:16384,availableMegabytes:2400,swapUsedMegabytes:800,swapOutMegabytesPerSecond:0,compressedMegabytes:null,pressure:"normal",swapFreeMegabytes:1000,swapVolumeFreeMegabytes:1500};
 const decision=decideHostWardenV1(HOST_WARDEN_POLICY_V1,host,[],{level:"calm",calmTicks:0});''')
text = text.replace('''host 3000 MB available (guard 1638 MB, danger 819 MB), swap 0 MB/s, pressure normal, headroom 4000 MB (guard 4096 MB, danger 2048 MB)");''', '''host 2400 MB available (guard 1638 MB, danger 819 MB), swap 0 MB/s, pressure normal, headroom 3383 MB (guard 3440 MB, danger 2048 MB)");''')
text = text.replace('''Host 3000 MB verfügbar (Wache 1638 MB, Gefahr 819 MB), Swap 0 MB/s, Druck normal, Reserve 4000 MB (Wache 4096 MB, Gefahr 2048 MB)");''', '''Host 2400 MB verfügbar (Wache 1638 MB, Gefahr 819 MB), Swap 0 MB/s, Druck normal, Reserve 3383 MB (Wache 3440 MB, Gefahr 2048 MB)");''')
open(MAIN, "w", encoding="utf-8").write(text)
print("main ok")

patch(MAIN, [
    (""" expect(short.signals.includes("SIGSTOP:21"),"with a shortage the subject that crossed its cap is the first victim").toBe(true);
 expect(short.signals.includes("SIGSTOP:22"),"the others keep running while the crosser covers the deficit").toBe(false);""",
     """ expect(short.signals.includes("SIGSTOP:21"),"the subject that crossed its cap holds 1800 MB, too much to pause (a stopped process keeps its footprint)").toBe(false);
 expect(short.signals.includes("SIGSTOP:22"),"a shortage suspends the cheaper others that a pause can still relieve").toBe(true);"""),
    (""" const roomy=await ceilingRun(unitRows(1700),{available:9000,pressure:"critical"});
 expect(roomy.signals,"a critical level with memory to spare (compressed memory, OS pressure) never kills a unit for a ceiling guessed by the policy: the ceiling is only a carving report until the host lacks memory").toEqual([]);
 expect(roomy.alarms.map(alarm=>[alarm.action,alarm.reason])).toEqual([["report","ceiling"]]);
 expect(roomy.result.counters.cancelled).toBe(0);""",
     """ const warn=await ceilingRun(unitRows(1700),{available:9000,pressure:"warn"});
 expect(warn.signals,"a warning with memory to spare never kills a unit for a ceiling guessed by the policy: the ceiling is only a carving report until the host lacks memory").toEqual([]);
 expect(warn.alarms.map(alarm=>[alarm.action,alarm.reason])).toEqual([["report","ceiling"]]);
 expect(warn.result.counters.cancelled).toBe(0);
 const roomy=await ceilingRun(unitRows(1700),{available:9000,pressure:"critical"});
 expect(roomy.signals,"the kernel at critical is danger whatever the available memory: the unit over its ceiling is ended first, with its linker").toEqual(["SIGKILL:11","SIGKILL:12"]);
 expect(roomy.alarms.map(alarm=>[alarm.action,alarm.reason])).toEqual([["cancel","ceiling"]]);
 expect(roomy.result.counters.cancelled).toBe(1);"""),
    (""" expect(decide("shelter: a sheltered worker paused past").actions,"a sheltered worker waits while another subject has not reached its pause deadline").toEqual([]);""",
     """ expect(decide("shelter: at severe danger a paused worker").actions.map(action=>[action.action,action.id]),"no pause first: at severe danger both paused subjects are cancelled, the one without a grant first").toEqual([["cancel","p332"],["cancel","p331"]]);"""),
])
print("rest ok")

CHURN = TESTS + "/🚨️swap-churn/🟦️.test.ts"
patch(CHURN, [
    ("""test("resume consumes only the expected page-in room above the physical guard floor",()=>{
 const policy=HOST_WARDEN_POLICY_V1,db=new Database(":memory:");""", """const ROOMY={...HOST_WARDEN_POLICY_V1,swapRoomMaximumBasisPoints:5000,swapRoomMaximumMegabytes:1048576,headroomGuardBasisPoints:2500};

test("resume consumes only the expected page-in room above the physical guard floor (the recorded hosts had the swap room of the law before the repair: its bound is pinned in the fixtures)",()=>{
 const policy=ROOMY,db=new Database(":memory:");"""),
    ("""test("warning recovery requires consecutive quiet samples before resuming",()=>{""", """test("warning recovery requires consecutive quiet samples before resuming",()=>{
 const HOST_WARDEN_POLICY_V1=ROOMY;"""),
    (""" expect(decide(host,[{...subjects[0]!,suspendedSeconds:0},subjects[1]!]).actions.some(action=>action.action==="cancel")).toBe(false);
 expect(decide(host,[{...subjects[0]!,suspended:false,suspendedSeconds:0}]).actions).toContainEqual({action:"suspend",id:"paused",reason:"danger"});""",
     """ expect(decide(host,[{...subjects[0]!,suspendedSeconds:0},subjects[1]!]).actions,"no pause first: a unit paused for 0 seconds is ended at once, the protected process stays").toEqual([{action:"cancel",id:"paused",reason:"danger"}]);
 expect(decide(host,[{...subjects[0]!,suspended:false,suspendedSeconds:0}]).actions,"a running unit is ended, never suspended, at danger").toEqual([{action:"cancel",id:"paused",reason:"danger"}]);"""),
])
CONTAIN = TESTS + "/🧱️containment/🟦️.test.ts"
patch(CONTAIN, [
    ("""test("a subject far above its grant is suspended before danger once the host has no spare memory, and is only counted while memory is spare",()=>{""", """test("a subject far above its grant raises the level once the host has no spare memory, is suspended only while a pause can still relieve (up to the footprint maximum) and is only counted while memory is spare",()=>{"""),
    (""" expect(decide(host)).toMatchObject({level:"guard",trigger:"grant",actions:[{action:"suspend",id:"g",reason:"guard"}]});""", """ const smaller={...subject,megabytes:1000,grantMegabytes:100};
 expect(decide(host,smaller)).toMatchObject({level:"guard",trigger:"grant",actions:[{action:"suspend",id:"g",reason:"guard"}]});
 expect(decide(host),"11600 MB are far too large to pause: a stopped process keeps its footprint, the level holds admissions and nothing is signalled").toMatchObject({level:"guard",trigger:"grant",actions:[]});"""),
    (""" expect(decide({...host,availableMegabytes:600},{...subject,suspended:true,suspendedSeconds:HOST_WARDEN_POLICY_V1.pauseDeadlineSeconds}).actions).toContainEqual({action:"cancel",id:"g",reason:"danger"});""", """ expect(decide({...host,availableMegabytes:600}).actions,"at danger the large subject is ended, never paused").toContainEqual({action:"cancel",id:"g",reason:"danger"});"""),
    ("""const policy:HostWardenPolicyV1={...HOST_WARDEN_POLICY_V1,calmMilliseconds:1,tightMilliseconds:1};""", """const policy:HostWardenPolicyV1={...HOST_WARDEN_POLICY_V1,calmMilliseconds:1,tightMilliseconds:1,suspendFootprintMaximumMegabytes:20000};"""),
])
HEALTHY = TESTS + "/🧘️healthy-paging/🔣️.json"
print("tests ok")
