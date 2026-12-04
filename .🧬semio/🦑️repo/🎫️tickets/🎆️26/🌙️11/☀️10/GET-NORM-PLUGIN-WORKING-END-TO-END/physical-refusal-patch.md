# Inert source patch: bounded physical refusal lane handoff

This text is review input only; it has not been applied. The owner-capability revision below supersedes the earlier driver callback that derives a hold from a generic path. The decision fixture physical-refusal-ports.test.ts runs without a broker, warden, production mutation or build and passes 13 assertions against a SQLite oracle. The structural fixture remains red until real wiring exists. Real broker and lane integration tests below remain required.

In native-build/🎟️admission/🟦️.ts, add the following property to the existing startAdmissionBrokerV1 options type:

```ts
onPhysicalRefusal?: () => void;
```

Replace only the body of the watchdog queue-expiration branch, preserving its enclosing condition and continue, with the following. All existing verdict calculations remain unchanged; the extra sample metadata is only for the optional callback. availableFor uses the existing real broker decision, including swap and warden.

```ts
waiting.splice(waiting.indexOf(entry), 1);
const physical = parentAllowance !== undefined && strictFinalLinkV1(entry.request) && running.size === 0 && entry.predictedBytes <= (parentBudget() ?? 0);
let room = 0, raw: number | undefined, level: "calm" | "guard" | "danger" | undefined;
if (physical) {
  try { raw = readAvailable(); room = Math.max(0, (raw ?? 0) - Math.floor(totalBytes * availablePolicy.marginBasisPoints / 10000)); } catch { room = 0; }
  try { level = readLevel(); } catch { level = undefined; }
}
const notify = physical && !entry.socket.destroyed && level === "calm" && raw !== undefined && Number.isSafeInteger(raw) && raw >= 0
  && raw - Math.floor(totalBytes * availablePolicy.marginBasisPoints / 10000) < entry.predictedBytes
  && availableFor(entry, raw, level, at).reason === "available";
giveBackGrowth(entry);
lastActivityMs = at;
changed = true;
say("expired", { unit: nameOf(entry), seconds: Math.round(waitedMs / 1000), minutes: Math.ceil(bounds.queueMilliseconds / 60000) });
const wire = admitDefinition("RefusalV1", { v: 1, op: "refused", reason: physical ? "physical-memory" : "parent-memory", predictedBytes: entry.predictedBytes, allowanceBytes: physical ? room : parentBudget() ?? 0 });
if (notify && !entry.socket.destroyed) { try { options.onPhysicalRefusal?.(); } catch {} }
if (!entry.socket.destroyed) entry.socket.end(JSON.stringify(wire) + "\n");
```

In native-build/🧩️component-pass/🟦️.ts, add this property to the existing object passed to startAdmissionBrokerV1. The existing imports already provide the control and native storage checks and the exact lane helper.

```ts
onPhysicalRefusal: () => {
  if (generation.kind !== "warm" || !options.environment.SEMIO_UNIT_CACHE_ROOT || stopped || signal.aborted) return;
  try {
    checkResourceLeaseControl(options.control);
    requireNativeStorageReservationV1(options.storage, options.control);
    holdLaneOfBuildDirectoryV1(options.environment.SEMIO_UNIT_CACHE_ROOT, generation.build, Date.now());
  } catch {}
},
```

The component driver is entered under withRepositoryComponentLaneV1, whose withAgentLaneV1 callback retains the pooled lane for the duration. This candidate relies on that existing outer ownership contract: the path helper alone proves lane path and metadata, not possession of its live claim. Before applying, add an integration test that the real driver is inside that exact lane callback when the broker fires, and that no late callback fires after release. If a valid driver can be launched outside this owner while naming another pooled lane, pass an explicit branded hold capability from the lane owner instead; the above patch would otherwise be insufficient. No speculative boolean or environment variable is a replacement for a lane capability.

Run a private real broker with fake clock, low queue bound, injected reads and a fake hook. Assert callback occurs exactly once before the same actual physical-memory wire for finite shortage, and never for unknown, calm-with-room, guard/danger, swap, parent shortage, other running unit, disconnected socket or nonfinal. Independently validate byte comparisons with SQLite. Use an owned temporary pool to prove exact build path hold, retry selection, 30-minute expiration, normal pressure eviction and cancelled/expired control refusal. Verify success, stage failures, and output/provenance unchanged. The mocks do not prove these integration properties or a measured capacity improvement.

## Owner-capability revision (supersedes the driver callback above)

In repo/🏃️process/🦀️cargo/🚪️launcher/🟦️.ts import holdLaneV1 from the existing unit-cache lane module and requireIssuedResourceControlRefinementV1 from the existing routing interface. Extend RepositoryCargoAgentLaneV1 with readonly holdForRestart: (writer: ResourceLeaseControl) => boolean. Inside withAgentLaneV1, in the callback passed to withLaneRetentionV1, create the capability immediately after entering and revoke it before any asynchronous cleanup. The exact changed lines are:

```ts
return await withLaneRetentionV1({lane,shared:options.sharedBuild,language,report:line=>{process.stderr.write(line+"\n");}},async()=>{let grown:(()=>number)|undefined,completed=false,holdLive=true;
const holdForRestart=(writer:ResourceLeaseControl):boolean=>{
 if(!holdLive||options.fresh===true)return false;
 try{
  requireIssuedResourceControlRefinementV1(options.control,writer);
  checkResourceLeaseControl(options.control);
  checkResourceLeaseControl(writer);
  requireNativeStorageReservationV1(options.storage,writer);
  return holdLaneV1(options.cacheRoot,lane.paths.id,Date.now());
 }catch{return false;}
};
try{
 // Existing storage-path validation, measurement and growth bookkeeping stay here.
 const result=await body(Object.freeze({target:lane.paths.target,build:lane.paths.build,lane:Object.freeze({id:lane.paths.id,root:lane.paths.base}),cold:lane.choice!=="warm",holdForRestart}));completed=true;return result;
}finally{holdLive=false;/* existing failed-growth computation and headroom.release follow unchanged */}
});
```

The closure takes no lane ID or root from its caller, and it is created only after the actual pooled lane is acquired. Its owner and writer controls must be live, the writer must be an authenticated refinement of the owner, and the original compiler storage reservation must still admit that writer. A fresh lane is not retained because existing withAgentLaneV1 cleanup removes freshId. The hold itself remains the existing finite best-effort 30-minute metadata hold, subject to normal pressure eviction. A saved closure is inert once body returns or throws and cleanup begins, before withLaneRetentionV1 releases the physical claim.

In plugin/🏗️build/🧩️driver-stages/🟦️.ts, in the object passed to runNativeBuildDriverV1 inside the withRepositoryComponentLaneV1 callback, add:

```ts
holdForRestart: lane.holdForRestart,
```

In native-build/🧩️component-pass/🟦️.ts add holdForRestart?: (writer: CompilerAdmissionControl) => boolean to NativeBuildDriverOptionsV1. Replace the earlier generic-path onPhysicalRefusal callback proposal with:

```ts
onPhysicalRefusal: () => {
 if (generation.kind !== "warm" || stopped || signal.aborted) return;
 try { checkResourceLeaseControl(options.control); options.holdForRestart?.(options.control); } catch {}
},
```

The existing holds for concurrent edit and killed units are unchanged; this new physical-refusal path has no generic path fallback. Before applying, verify the driver control passed through withRepositoryCargoPassInputsV1 is actually a refinement of the lane control used by withAgentLaneV1. If it is not, thread the genuinely issued writer control from the existing input continuation rather than weakening the relationship. Verify holdLaneV1 export and resolution when building the actual module.

The ticket-only physical-refusal-owned-lane.test.ts exercises a small mock-port analogue with a SQLite record of the only held root/id: matching active control succeeds, mismatched and invalid control fail, fresh lane fails, failed hold is best effort, cancellation fails and an escaped capability fails after its owning callback ends. It passes 9 assertions. It is not proof of actual issued controls or physical lease ownership. Required production tests must run the real owner/driver wiring under private mocked storage and real issued controls, assert no hold after callback exit or cancellation and no ability to name another lane, and verify TTL and pressure reclamation with the existing isolated restart-hold suite.

## Real issued control and private pooled lane probe

physical-refusal-real-lane.test.ts creates a unique private store under this ticket generated directory, with no repository cache marker and no disk image lifecycle. It uses the actual acquirePooledLaneV1, withLaneRetentionV1, holdLaneV1, pool read/reacquire, issued control refinement and native reservation checks. The native storage reservation is genuine but uses the same isolated physical port pattern as the existing storage gate test; it is not a real mounted Native image. The test passes 11 assertions: a sibling control cannot hold, the actual descendant can mark only the acquired lane, an escaped closure cannot hold after owner scope, the hold expires at its exact timestamp, matching reacquisition is warm and clears it. Its temporary private store is removed in finally.

This exercises a real issued/refined resource control used as a writer input, but it does not enter withCompilerWorkspaceSharedWriteV1: that entry requires a real registered compiler workspace owner and backed headroom lifetime, not supplied by the isolated physical port. Therefore this probe does not establish that the real driver writer control is a qualifying descendant or that the real writer/lease composition is preserved. The real broker, full owner/driver wiring, pressure eviction, and live-run memory behavior remain untested. No host warden, Cargo, graph, active cache lane, or disk image was started or mutated.
