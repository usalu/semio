/** 📸️ Holds one repo-managed source snapshot through acceptance builds. */
import { existsSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { createHeldSourceRaterV1, sealAndHoldV1, scheduledHeldSourceV1, runAcceptanceChildV1, publishAcceptedMeasurementV1 } from "./acceptance-capacity.ts";

const ticket = import.meta.dir;
const root = resolve(ticket, "../../../../../../..");
const generated = join(ticket, "🗑️generated");
const tag = process.argv[2];
const measureNative = process.argv[3] === "--measure-native";
const nativeDemo = measureNative ? undefined : process.argv[3];
const nativeFiles = process.argv.slice(4, 6);
const nativeSeed = measureNative ? process.argv[6] : undefined;
if (tag !== undefined && !/^[a-z0-9][a-z0-9-]{0,40}$/.test(tag)) throw Error("Invalid acceptance snapshot tag");
if (measureNative && (tag === undefined || nativeFiles.length !== 2 || process.argv.length > 7 || process.env.PROCESS_ACCEPTANCE_OWN_CAPACITY !== "1"))
 throw Error("Native source measurement requires a tag, Viewer and mesh paths, and its own capacity grant");
if (nativeSeed !== undefined && !/^[a-z0-9][a-z0-9-]{0,40}$/.test(nativeSeed))
 throw Error("Invalid previous native source tag");
if (nativeDemo !== undefined && (tag === undefined || !/^[a-z0-9][a-z0-9-]{0,60}$/.test(nativeDemo))) throw Error("Invalid native descriptor run tag");
const stem = tag === undefined ? "acceptance-source" : `acceptance-source-${tag}`;
const file = join(generated, `${stem}.json`);
const stop = join(generated, `${stem}.STOP`);
const measurement = measureNative ? {
 output: join(generated, `${tag}-native-source-requests.json`),
 staged: join(generated, `${tag}-native-source-requests.${process.pid}.pending`),
} : undefined;
if (tag !== undefined && (existsSync(file) || existsSync(stop))) throw Error("Acceptance snapshot tag already used");
const engine = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🟦️.ts");
const { snapshotBaseV1, snapshotCaptureV1, snapshotTakeLaneV1 } = await import(pathToFileURL(engine).href);
const cancellation = new AbortController();
const stage = (name:string, pid?:number) => { if (measurement || nativeDemo !== undefined) console.error(`[acceptance] ${new Date().toISOString()} ${name}${pid === undefined ? "" : ` pid=${pid}`}`); };
process.on("SIGINT", () => cancellation.abort());
process.on("SIGTERM", () => cancellation.abort());

async function hold(shrink?: (target: number) => Promise<number>, ready?: () => void): Promise<void> {
 const base = await snapshotBaseV1(root);
 const stableLane = !measureNative && (tag === undefined || process.env.PROCESS_ACCEPTANCE_REUSE_LANE === "1");
 const lane = stableLane ? "process-acceptance-d1201" : `process-acceptance-${nativeSeed ?? tag}`;
 if (nativeSeed !== undefined) {
  const prior = JSON.parse(readFileSync(join(generated, `acceptance-source-${nativeSeed}.json`), "utf8"));
  if (prior.mode !== "root" || prior.consistent !== true || prior.liveRoot !== root || prior.snapshotRoot !== join(base, lane))
   throw Error("Previous source receipt does not match the requested warm lane");
 }
 const lease = await snapshotTakeLaneV1(base, lane);
 if (nativeSeed !== undefined && lease.lane !== lane) {
  lease.release();
  throw Error("Previous native source lane is still owned");
 }
 const rater = shrink && !measureNative && nativeDemo === undefined ? createHeldSourceRaterV1({ signal: cancellation.signal, shrink }) : undefined;
 let reported = 1024;
 await sealAndHoldV1({
  seal: async () => {
   const capture = (attempt: number) => snapshotCaptureV1({ root, lane: lease.lane, mode: "root" }, { base, signal: cancellation.signal, beforeRound: (round: number) => console.error(`Capturing source snapshot, attempt ${attempt}, round ${round}`) });
   let attempt = 1, receipt = await capture(attempt);
   while (!receipt.consistent) {
    console.error(`Source capture remained inconsistent after attempt ${attempt}: ${JSON.stringify(receipt.moved ?? [])}`);
    await Bun.sleep(2000);
    cancellation.signal.throwIfAborted();
    receipt = await capture(++attempt);
   }
   cancellation.signal.throwIfAborted();
   return receipt;
  },
  settle: () => Bun.gc(true),
  ...(rater ? { shrink: async () => {
   reported = await rater.initial(process.memoryUsage().rss);
   console.log(`Acceptance source reservation ${reported} MB`);
  }} : {}),
  publish: receipt => {
   cancellation.signal.throwIfAborted();
   const pending = `${file}.${process.pid}.pending`;
   writeFileSync(pending, JSON.stringify(tag === undefined ? receipt : { ...receipt, holderPid: process.pid }));
   renameSync(pending, file);
   console.log(`Held snapshot ${receipt.digest} with ${receipt.files} files`);
   ready?.();
  },
  hold: async () => {
   if (measurement || nativeDemo !== undefined) {
    const command = measurement
     ? ["repo", "tools", "exec", "--light", "bun", "--", join(ticket, "measure-retained-native-source.ts"), file, String(process.pid), ...nativeFiles, measurement.staged]
     : ["repo", "tools", "exec", "--light", "python3", "--", join(ticket, "native-sealed-demo.py"), tag!, nativeDemo!];
    cancellation.signal.throwIfAborted();
    await runAcceptanceChildV1(command, root, { ...process.env, SEMIO_ACCEPTANCE_SNAPSHOT_OWNER: String(process.pid) }, cancellation.signal, stage);
    return;
   }
   while (!cancellation.signal.aborted && !existsSync(stop)) {
    await Bun.sleep(2000);
    if (cancellation.signal.aborted || existsSync(stop)) break;
    const target = await rater?.sample(process.memoryUsage().rss);
    if (target !== undefined && target < reported) { reported = target; console.log(`Acceptance source reservation ${target} MB`); }
   }
  },
  release: () => { stage("snapshot-release-start"); lease.release(); stage("snapshot-released"); },
 });
}

if (process.env.PROCESS_ACCEPTANCE_OWN_CAPACITY === "1") {
 if (process.env.SEMIO_HOST_CAPACITY_GRANT || process.env.SEMIO_HOST_CAPACITY === "off") throw Error("Acceptance source requires its own live capacity grant");
 const gatePath = join(root, "🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts");
 const policyPath = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json");
 const { withHostCapacityV1, hostCapacityDirectoryV1, readHostCapacityPolicyV1, newHostCapacityIdV1 } = await import(pathToFileURL(gatePath).href);
 const policy = readHostCapacityPolicyV1((await import(pathToFileURL(policyPath).href)).default.hostCapacity);
 const control = { signal: cancellation.signal, remainingMilliseconds: () => null, publish: () => undefined, yieldContinuation: () => new Promise<void>(resolve => setImmediate(resolve)) };
 const request = { id: newHostCapacityIdV1(), operation: "command", priority: "batch", minimumJobs: 1, preferredJobs: 1, fixedMegabytes: 1024, perJobMegabytes: 0, cpuPerJob: 1, retainReservation: true, label: `process-source:${tag ?? "untagged"}` };
 const schedulerRoot = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler");
 const {runScheduledV1, SCHEDULED_JOB_V1} = await import(pathToFileURL(join(schedulerRoot, "🎟️ticket/🟦️.ts")).href);
 const {openHostSchedulerStoreV1} = await import(pathToFileURL(join(schedulerRoot, "📈️learn/🟦️.ts")).href);
 const {currentAgentSessionV1} = await import(pathToFileURL(join(root, "🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🪪️agent-sessions/🟦️.ts")).href);
 const {randomUUID} = await import("node:crypto");
 const session=currentAgentSessionV1({environment:process.env}),store=openHostSchedulerStoreV1(process.env);
 const job={id:randomUUID(),agent:session.agent.id,workspace:session.worktree,class:"plan",priority:"agent",depth:0,key:`process-source:${tag ?? "untagged"}`,weight:Math.max(1,Math.round(session.budget.weight)),estimate:{class:"phase:compile",floorMegabytes:0,limitMegabytes:1024}};
 const schedule = (work: (context: {signal:AbortSignal})=>Promise<{exit:"ok"}>, signal: AbortSignal) => runScheduledV1(store,job,async (context: {jobId:string;signal:AbortSignal}) => {
  const previous=process.env[SCHEDULED_JOB_V1];process.env[SCHEDULED_JOB_V1]=context.jobId;
  try{return await work(context)}finally{if(previous===undefined)delete process.env[SCHEDULED_JOB_V1];else process.env[SCHEDULED_JOB_V1]=previous;}
 },{signal,onQueued:(position:number)=>console.error(`Source capture queued at ${position}`)});
 const runHolder = async (ready:()=>void, signal:AbortSignal) => {
  const abort=()=>cancellation.abort(signal.reason);signal.addEventListener("abort",abort,{once:true});if(signal.aborted)abort();
  try{await withHostCapacityV1({ directory: hostCapacityDirectoryV1(process.env), policy, request, control, environment: process.env }, async (handle: { inherited: boolean; bypassed: boolean; reservedMegabytes: number; environment: Record<string,string>; shrink?: (target:number)=>Promise<number>; preempted?: AbortSignal }) => {
   if (handle.inherited || handle.bypassed || handle.reservedMegabytes !== 1024 || !handle.shrink) throw Error("Acceptance source did not receive its own 1024 MB shrinkable grant");
   Object.assign(process.env, handle.environment);
   const preempt = () => cancellation.abort(handle.preempted?.reason);
   handle.preempted?.addEventListener("abort", preempt, { once: true });
   if (handle.preempted?.aborted) preempt();
   try { await hold(handle.shrink,ready); stage("capacity-body-finished"); } finally { handle.preempted?.removeEventListener("abort", preempt); }
  }); stage("capacity-returned");}finally{signal.removeEventListener("abort",abort);}
 };
 if(!measureNative&&nativeDemo===undefined)await scheduledHeldSourceV1(schedule,runHolder,cancellation.signal);
 else {
  try {
   const result = await schedule(async context => {
    await runHolder(() => undefined, context.signal);
    if (process.exitCode) throw Error(`Native source task exited ${process.exitCode}`);
    stage("scheduler-work-finished");
    return { exit: "ok" };
   }, cancellation.signal);
   stage("scheduler-returned");
   if (measurement) await publishAcceptedMeasurementV1(store, result, job, cancellation.signal, () => renameSync(measurement.staged, measurement.output));
   else if (result.exit !== "ok" || result.shared) throw Error("Native source capture did not own its scheduled ticket");
  } finally { if (measurement) rmSync(measurement.staged, { force: true }); }
 }
} else await hold();
