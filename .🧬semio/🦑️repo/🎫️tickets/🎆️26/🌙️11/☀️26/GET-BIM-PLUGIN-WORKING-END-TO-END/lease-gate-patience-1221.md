# Try-acquisitions refused at the shared directory gate

## Verdict

Confirmed. `🧰️framework/🔨️modules/🏃️process/🔒️leases/🟦️.ts`:

- line 389, `directoryAdmission`: `patience = !cleanup && options.timeoutMs === 0 ? options.admissionPatienceMs ?? 0 : 0`. With neither set by the caller, the internal gate `resource-directory-admission:v1` is tried once, and any holder of it ends the request with `ResourceLeaseTimeoutErrorV1`, whatever the state of the requested resource.
- line 453, `acquireFreshResourceLeaseV1`, and the queued path already pass the gate policy `admissionPatienceMilliseconds` (5000).

`persistentOptionsGuardV1` (`…/💾️storage/🧹️cleanup/🎛️command/🟦️.ts` line 341) passes only `timeoutMs: 0` for `wait = false`, so it has the gap.

## Other callers with the same gap

Passing patience today: `acquireFreshResourceLeaseV1` and its retrying form, `📦️artifacts/📤️publication` line 103, and the two store-bound retention host calls. Every other `timeoutMs: 0` acquisition through the public entries has the gap, among them:

- native build: `🔒️lease` line 83, `💾️storage/🧱️fixed` 267 and 309, `📤️publication/🎛️owner` 89 and 103, `📤️publication/🌐️platform` 34 to 110, `🧹️whole` 167, `🔒️mapping` 76, `🍎️image` 44, `🌐️platform` 231, the boot recovery calls, `💾️cache/🏗️producer` 20
- `🏗️build/🎟️capacity/🎫️lease` 82 (core leases)
- repo caching and build modules: unit cache, compiler code leases, Nx put slots and graph pool, dependency generation, cache GC command, graph host, cargo workspace lock and preparation
- plugin describe release handoff

So the fix belongs in the lease module, not in each caller. `acquireExistingSharedResourceLeaseV1` does not pass through `directoryAdmission` and retries on its own; it is unaffected.

## Fix

- A try-acquisition (operation `open`) waits the gate policy patience at the gate by default. `admissionPatienceMs: 0` keeps a single attempt.
- The requested resource is still tried once: a conflicting holder refuses at once.
- Retirement sweeps and queue publication keep their behaviour (no default patience).
- The polling loop `acquireWaitingOutsideGate` passes 0, so it keeps its own pace, progress reports and deadline.

No change in the cleanup command is needed. The explicit patience in `acquireFreshResourceLeaseV1` is now equal to the default.

## Verification (from scratch space, patched module served by a Bun preload)

- New test `🚦️try-patience`, gate held by SQLite itself: fails on the live tree (`a free image is taken although the gate is busy for a moment`, expected acquired, received refused), passes with the patch (10 expects). It also checks that a held image refuses without waiting and that a gate busy for good still refuses.
- 54 lease test files run one by one, live and patched: identical results, 345 pass and 18 fail on both.
- Not run: lease tests that need the repo test harness (among them `🔒️resource-leases`, `⚔️concurrency`, the claim and inventory laws), the native build storage tests, typecheck.

## Apply

```
awk '/^```diff$/{f=1;next} /^```$/{f=0} f' ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/lease-gate-patience-1221.md" | patch -p1
```

## Patch

```diff
--- a/🧰️framework/🔨️modules/🏃️process/🔒️leases/🟦️.ts
+++ b/🧰️framework/🔨️modules/🏃️process/🔒️leases/🟦️.ts
@@ -43,7 +43,7 @@
   readonly onWait?: (progress: LeaseWait) => void | Promise<void>;
   readonly control?: ResourceLeaseControl;
   readonly maximumDatabaseBytes?: number;
-  /** ⌛️ How long a request that must not wait for its resource (timeout 0) still waits for the directory admission gate, which is held only for microseconds. Only callers that wait for the gate as part of the queue protocol pass it; a real try-lock passes nothing and stays a single attempt. */
+  /** ⌛️ How long a request that must not wait for its resource (timeout 0) still waits for the directory admission gate, which openers and sweeps hold only for a moment; the requested resource itself is tried once. Omitted, an acquisition waits the gate policy `admissionPatienceMilliseconds` and a retirement sweep does not wait; 0 refuses a busy gate at once. */
   readonly admissionPatienceMs?: number;
 };
 /** 📂️ Admits the actual database, every SQLite sidecar and optional queue ticket before any mkdir. */
@@ -386,7 +386,7 @@
 /** 🚪️ Identifies the exact bounded admission request without granting or renewing custody. */
 export interface ResourceLeaseAdmissionTimeoutV1{readonly version:1;readonly operation:"open"|"queue-publish"|"queue-sweep"|"claims-read"|"resource-retirement"|"claims-retirement";readonly directory:string;readonly resource:string;readonly requestedMode:ResourceAccess["mode"];readonly mode:ResourceAccess["mode"];readonly elapsedMs:number;readonly admissionElapsedMs:number;readonly timeoutMs:number|null;readonly remainingMsAtEntry:number|null;}
 async function directoryAdmission(options:LeaseOptions,mode:ResourceAccess["mode"],started:number,cleanup?:CleanupLeaseScope,operation:ResourceLeaseAdmissionTimeoutV1["operation"]="open"):Promise<ResourceLease>{
- const entered=Date.now(),patience=!cleanup&&options.timeoutMs===0?options.admissionPatienceMs??0:0,patient=!cleanup&&operation==="queue-publish"&&(options.timeoutMs??0)>0,slice=leaseOrderPolicyV1().gate.admissionPatienceMilliseconds;admissionFinalizer.retry();try{for(;;)try{return await acquireUngatedResourceLease({...options,...patience>0?{timeoutMs:patience}:patient?{timeoutMs:slice}:{},resource:admissionResource,mode,maximumDatabaseBytes:retirementSchema.properties.maximumDatabaseBytes.const},patient?Date.now():patience>0?entered:started,undefined,cleanup);}catch(error){if(!patient||!(error instanceof ResourceLeaseTimeoutErrorV1)||error.message!=="Resource lease timed out: "+admissionResource)throw error;options.signal.throwIfAborted();}}catch(error){if(error instanceof Error&&error.message==="Resource lease timed out: "+admissionResource&&Object.isExtensible(error)&&!Object.hasOwn(error,"resourceLeaseAdmission")){const now=Math.max(entered,Date.now()),context:ResourceLeaseAdmissionTimeoutV1=Object.freeze({version:1,operation,directory:resolve(options.directory),resource:options.resource,requestedMode:options.mode,mode,elapsedMs:Math.max(0,now-started),admissionElapsedMs:now-entered,timeoutMs:options.timeoutMs??null,remainingMsAtEntry:options.timeoutMs===undefined?null:Math.max(0,options.timeoutMs-Math.max(0,entered-started))});Object.defineProperty(error,"resourceLeaseAdmission",{value:context,enumerable:true});}throw error;}
+ const entered=Date.now(),slice=leaseOrderPolicyV1().gate.admissionPatienceMilliseconds,patience=!cleanup&&options.timeoutMs===0?options.admissionPatienceMs??(operation==="open"?slice:0):0,patient=!cleanup&&operation==="queue-publish"&&(options.timeoutMs??0)>0;admissionFinalizer.retry();try{for(;;)try{return await acquireUngatedResourceLease({...options,...patience>0?{timeoutMs:patience}:patient?{timeoutMs:slice}:{},resource:admissionResource,mode,maximumDatabaseBytes:retirementSchema.properties.maximumDatabaseBytes.const},patient?Date.now():patience>0?entered:started,undefined,cleanup);}catch(error){if(!patient||!(error instanceof ResourceLeaseTimeoutErrorV1)||error.message!=="Resource lease timed out: "+admissionResource)throw error;options.signal.throwIfAborted();}}catch(error){if(error instanceof Error&&error.message==="Resource lease timed out: "+admissionResource&&Object.isExtensible(error)&&!Object.hasOwn(error,"resourceLeaseAdmission")){const now=Math.max(entered,Date.now()),context:ResourceLeaseAdmissionTimeoutV1=Object.freeze({version:1,operation,directory:resolve(options.directory),resource:options.resource,requestedMode:options.mode,mode,elapsedMs:Math.max(0,now-started),admissionElapsedMs:now-entered,timeoutMs:options.timeoutMs??null,remainingMsAtEntry:options.timeoutMs===undefined?null:Math.max(0,options.timeoutMs-Math.max(0,entered-started))});Object.defineProperty(error,"resourceLeaseAdmission",{value:context,enumerable:true});}throw error;}
 }
 async function acquireUnderAdmission(options:LeaseOptions,gate:ResourceLease,started:number,cleanup?:CleanupLeaseScope):Promise<ResourceLease>{requireAdmission(gate,options.directory);return acquireUngatedResourceLease(options,started,database=>protectAdmission(gate,database),cleanup);}
 function closeDatabase(database:LeaseDatabase,gate?:ResourceLease):void{try{database.close();}catch(error){if(gate)protectAdmission(gate,database);throw error;}}
@@ -582,7 +582,7 @@
  const policy=leaseOrderPolicyV1().gate,tracked=trackedAcquisition.getStore(),guard=tracked&&tracked.resource===options.resource&&tracked.directory===resolve(options.directory)?tracked.guard:undefined;
  let nextProgress=0,poll=policy.pollInitialMilliseconds;
  for(;;){
-  try{return await acquireHoldingGate({...options,timeoutMs:0},Date.now());}
+  try{return await acquireHoldingGate({...options,timeoutMs:0,admissionPatienceMs:0},Date.now());}
   catch(error){if(!(error instanceof Error)||error.message!=="Resource lease timed out: "+options.resource)throw error;}
   const elapsedMs=Date.now()-started;
   if(remaining(options,started)<=0)throw leaseTimeoutErrorV1(options,started);
--- /dev/null
+++ b/🧰️framework/🔨️modules/🏃️process/🔒️leases/🧪️tests/🚦️try-patience/🔣️.json
@@ -0,0 +1,48 @@
+{
+ "gatePatienceMilliseconds": 1000,
+ "resource": "native-fixed-image:/x/p-0",
+ "cases": [
+  {
+   "name": "a free image is taken although the gate is busy for a moment",
+   "held": null,
+   "requested": "shared",
+   "gateBusyMilliseconds": 200,
+   "outcome": "acquired"
+  },
+  {
+   "name": "a shared holder admits a second shared try behind a busy gate",
+   "held": "shared",
+   "requested": "shared",
+   "gateBusyMilliseconds": 200,
+   "outcome": "acquired"
+  },
+  {
+   "name": "an exclusive holder refuses a shared try at once",
+   "held": "exclusive",
+   "requested": "shared",
+   "gateBusyMilliseconds": 0,
+   "outcome": "held"
+  },
+  {
+   "name": "a shared holder refuses an exclusive try at once",
+   "held": "shared",
+   "requested": "exclusive",
+   "gateBusyMilliseconds": 0,
+   "outcome": "held"
+  },
+  {
+   "name": "an exclusive holder still refuses once a busy gate opens",
+   "held": "exclusive",
+   "requested": "shared",
+   "gateBusyMilliseconds": 200,
+   "outcome": "held"
+  },
+  {
+   "name": "a gate that stays busy refuses after the patience",
+   "held": null,
+   "requested": "shared",
+   "gateBusyMilliseconds": null,
+   "outcome": "gate"
+  }
+ ]
+}
--- /dev/null
+++ b/🧰️framework/🔨️modules/🏃️process/🔒️leases/🧪️tests/🚦️try-patience/🟦️.ts
@@ -0,0 +1,35 @@
+import {afterAll,expect,test} from "bun:test";
+import {Database} from "bun:sqlite";
+import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
+import {tmpdir} from "node:os";
+import {join,resolve} from "node:path";
+import policy from "../../🧭️order/🔣️policy.json";
+import corpus from "./🔣️.json";
+
+/** 🚦️ Contract: a try-acquisition (timeout 0) is immediate for its resource and patient at the directory admission gate. A gate busy for a moment is waited out, a conflicting holder of the resource is refused without waiting, and a gate busy for longer than the patience ends in the typed refusal. SQLite holds the gate here.
+ * @see ../../🧭️order/🧬️schema/🔣️.json the gate policy */
+const root=mkdtempSync(join(resolve(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir()),"try-patience-")),file=join(root,"policy.json"),patience=corpus.gatePatienceMilliseconds;
+writeFileSync(file,JSON.stringify({...policy,gate:{...policy.gate,admissionPatienceMilliseconds:patience}}));
+process.env.SEMIO_LEASE_ORDER_POLICY=file;process.env.SEMIO_LEASE_ORDER="off";
+afterAll(()=>rmSync(root,{recursive:true,force:true}));
+
+test("a try-acquisition waits for the shared gate and never for the holder of its resource",async()=>{
+ const {acquireResourceLease,resourceLeasePathV1,ResourceLeaseTimeoutErrorV1}=await import("../../🟦️.ts");
+ const signal=new AbortController().signal;
+ for(const [index,row] of corpus.cases.entries()){
+  const directory=join(root,String(index)),request={directory,resource:corpus.resource,signal,timeoutMs:0};
+  (await acquireResourceLease({...request,mode:"exclusive"})).release();
+  const held=row.held===null?undefined:await acquireResourceLease({...request,mode:row.held as "shared"|"exclusive"});
+  const gate=new Database(resourceLeasePathV1(directory,"resource-directory-admission:v1"),{readwrite:true,create:false});
+  let locked=false;const unlock=()=>{if(locked){gate.exec("ROLLBACK");locked=false;}};
+  if(row.gateBusyMilliseconds!==0){gate.exec("PRAGMA busy_timeout=0;BEGIN EXCLUSIVE");locked=true;}
+  const timer=row.gateBusyMilliseconds?setTimeout(unlock,row.gateBusyMilliseconds):undefined,started=Date.now();
+  try{
+   const outcome=await acquireResourceLease({...request,mode:row.requested as "shared"|"exclusive"}).then(lease=>{lease.release();return "acquired";},error=>{if(!(error instanceof ResourceLeaseTimeoutErrorV1))throw error;return "refused";});
+   const elapsed=Date.now()-started;
+   expect(outcome,row.name).toBe(row.outcome==="acquired"?"acquired":"refused");
+   if(row.outcome==="held")expect(elapsed,row.name).toBeLessThan((row.gateBusyMilliseconds??0)+patience/2);
+   if(row.outcome==="gate")expect(elapsed,row.name).toBeGreaterThanOrEqual(patience-60);
+  }finally{clearTimeout(timer);unlock();gate.close(true);held?.release();}
+ }
+});
```
