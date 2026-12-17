import { spawn, spawnSync } from "node:child_process";
import { closeSync, constants, createReadStream, existsSync, fstatSync, lstatSync, openSync, readSync, realpathSync, writeSync } from "node:fs";
import { basename, join } from "node:path";
import { userInfo } from "node:os";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { readProcessStartV1 } from "../../../../🔖️identity/🟦️.ts";
import { preparePersistentPhysicalLockV1 } from "../../../../🔒️leases/📁️physical/🟦️.ts";
import { sendRecordedSignalV1 } from "../../../../🪓️termination/🟦️.ts";
import { hostCapacityDirectoryV1 } from "../../🎫️gate/📖️status/🟦️.ts";
import { HOST_WARDEN_ENTRY_V1, HOST_WARDEN_POLICY_V1 as policy, isHostWardenV1 } from "../🟦️.ts";
import { hostWardenCodeDigestV1 } from "../🔁️loop/🟦️.ts";
import { hostWardenDirectoryV1, wardenProcessStartV1 } from "../📖️process/🟦️.ts";

type Owner = Readonly<{ pid: number; start: string; code: string }>;
type LiveOwner = Owner & Readonly<{ mode: "observe" | "enforce" }>;
type Recovery = Readonly<{ owner: Owner; code: string; signal: AbortSignal }>;
type Candidate = Owner & Readonly<{ alive: () => boolean; arm: () => Promise<boolean> }>;
type RecoveryPorts = Readonly<{
  now: () => number;
  source: () => string;
  owner: () => LiveOwner | undefined;
  stage: (request: Omit<Recovery, "signal"> & { mode: LiveOwner["mode"] }, signal: AbortSignal) => Promise<Candidate | undefined>;
  release: (owner: Owner) => boolean;
  sleep: (milliseconds: number, signal: AbortSignal) => Promise<unknown>;
}>;
type RecoveryResult = "refused" | "unready" | "released" | "replaced";

const codeOf = (value: string): boolean => /^[0-9a-f]{16}$/u.test(value);
const sameOwner = (value: Owner | undefined, expected: Owner): boolean =>
  value?.pid === expected.pid && value.start === expected.start && value.code === expected.code;

function untilStopped<T>(work: Promise<T>, signal: AbortSignal): Promise<T | undefined> {
  return new Promise((resolve, reject) => {
    const stop = () => resolve(undefined);
    if (signal.aborted) resolve(undefined);
    else signal.addEventListener("abort", stop, { once: true });
    work.then(resolve, reject).finally(() => signal.removeEventListener("abort", stop));
  });
}

/** 🤝️ Revalidates predecessor and successor after both private proofs, before the one graceful release. */
export async function recoverHostWardenV1(request: Recovery, ports: RecoveryPorts): Promise<RecoveryResult> {
  const operation = AbortSignal.any([request.signal, AbortSignal.timeout(policy.handoverWaitMilliseconds)]);
  const stage = new AbortController();
  const deadline = ports.now() + policy.handoverWaitMilliseconds;
  let released = false;
  try {
    const stillCurrent = () => !operation.aborted && ports.now() < deadline && ports.source() === request.code;
    const owner = ports.owner();
    if (!Number.isSafeInteger(request.owner.pid) || request.owner.pid < 2 || !request.owner.start ||
        !codeOf(request.owner.code) || !codeOf(request.code) || request.owner.code === request.code ||
        !owner || !sameOwner(owner, request.owner) || !stillCurrent()) return "refused";
    const candidate = await untilStopped(ports.stage({ owner: request.owner, code: request.code, mode: owner.mode }, stage.signal), operation);
    if (!candidate || candidate.code !== request.code || candidate.pid === owner.pid || !candidate.start || !candidate.alive()) return "unready";
    if (!await untilStopped(candidate.arm(), operation)) return "unready";
    if (!stillCurrent() || !sameOwner(ports.owner(), request.owner) || !candidate.alive()) return "refused";
    if (!ports.release(request.owner)) return "refused";
    released = true;
    while (!operation.aborted && ports.now() < deadline && candidate.alive()) {
      if (sameOwner(ports.owner(), candidate)) return "replaced";
      await ports.sleep(100, operation);
    }
    return "released";
  } catch { return released ? "released" : "refused"; }
  finally { if (!released) stage.abort(); }
}

function ownedPath(path: string): boolean {
  const row = lstatSync(path);
  return row.uid === process.getuid?.() && (row.mode & 0o022) === 0 && !row.isSymbolicLink();
}

function readOwned(path: string, maximumBytes: number): unknown {
  let fd: number | undefined;
  try {
    if (!ownedPath(path)) return;
    fd = openSync(path, constants.O_RDONLY | (constants.O_NOFOLLOW ?? 0));
    const first = fstatSync(fd, { bigint: true });
    if (!first.isFile() || first.nlink !== 1n || first.uid !== BigInt(process.getuid!()) || (first.mode & 0o022n) !== 0n || first.size > BigInt(maximumBytes)) return;
    const data = Buffer.alloc(Number(first.size)), tail = Buffer.alloc(1);
    for (let offset = 0; offset < data.length;) {
      const count = readSync(fd, data, offset, data.length - offset, offset);
      if (count === 0) return;
      offset += count;
    }
    const stamp = (row: typeof first) => [row.dev, row.ino, row.uid, row.mode, row.nlink, row.size, row.mtimeNs, row.ctimeNs].join(":");
    if (readSync(fd, tail, 0, 1, data.length) || stamp(first) !== stamp(fstatSync(fd, { bigint: true })) ||
        stamp(first) !== stamp(lstatSync(path, { bigint: true }))) return;
    return JSON.parse(data.toString("utf8"));
  } catch { return undefined; }
  finally { if (fd !== undefined) closeSync(fd); }
}

const canonicalDirectory = (): string => {
  const active=realpathSync(hostWardenDirectoryV1());
  const directory=realpathSync(hostWardenDirectoryV1(hostCapacityDirectoryV1({},process.platform,userInfo().homedir)));
  if (active!==directory||!ownedPath(directory)||!lstatSync(directory).isDirectory()) throw Error("Warden recovery requires the owned default host directory");
  return directory;
};

function liveOwner(directory: string): LiveOwner | undefined {
  const state = readOwned(join(directory, policy.stateFile), 1048576), lock = readOwned(join(directory, policy.lockFile), 1024);
  if (!isHostWardenV1("Lock", lock) || typeof state !== "object" || state === null) return;
  const facts = lock as Pick<Owner, "pid" | "start">;
  const row = state as { version?: unknown; pid?: unknown; atMs?: unknown; code?: unknown; mode?: unknown };
  const now = Date.now();
  if (row.version !== 1 || row.pid !== facts.pid || !facts.start || wardenProcessStartV1(facts.pid) !== facts.start ||
      typeof row.code !== "string" || !codeOf(row.code) || typeof row.atMs !== "number" || !Number.isSafeInteger(row.atMs) ||
      row.atMs > now || now - row.atMs > policy.staleMilliseconds || row.mode !== "observe" && row.mode !== "enforce") return;
  return { ...facts, code: row.code, mode: row.mode };
}

const supported = (): boolean => process.platform === "darwin" || process.platform === "linux";

const MAIN=fileURLToPath(new URL(HOST_WARDEN_ENTRY_V1,new URL("../🔁️loop/🟦️.ts",import.meta.url)));
const WORKSPACE=MAIN.split(/[\\/]🧰️framework[\\/]/)[0]!;

function executesWarden(pid:number):boolean{
  const processInfo=spawnSync("ps",["-ww","-p",String(pid),"-o","command="],{encoding:"utf8",timeout:policy.commandMilliseconds,maxBuffer:16384});
  const line=processInfo.stdout?.trim()??"",marker=" "+MAIN,start=line.indexOf(marker);
  if(processInfo.status!==0||start<1||basename(line.slice(0,start))!=="bun")return false;
  const args=line.slice(start+marker.length);
  return (args===""||args.startsWith(" --"))&&!/(?:^|\s)--within(?:\s|$)/u.test(args);
}

/** 🔏️ Stages a successor and authenticates its ready and armed acknowledgments on private pipes. */
export async function stageHostWardenRecoveryV1(
  request: Omit<Recovery, "signal"> & { mode: LiveOwner["mode"] }, directory: string, signal: AbortSignal, main=MAIN,
): Promise<Candidate | undefined> {
  const log = openSync(join(directory, policy.logFile), "a");
  try {
    const child = spawn(process.execPath, [main, "--recovery-candidate", JSON.stringify(request)], {
      cwd: WORKSPACE, detached: true,
      stdio: ["ignore", log, log, "pipe", "pipe"], windowsHide: true,
    });
    child.unref();
    const out = child.stdio[3], input = child.stdio[4];
    const alive = () => child.pid !== undefined && child.exitCode === null && child.signalCode === null;
    const abort = () => { out?.destroy(); input?.destroy(); if (alive()) child.kill("SIGTERM"); };
    signal.addEventListener("abort", abort, { once: true });
    child.once("exit", () => signal.removeEventListener("abort", abort));
    if (signal.aborted || !out || !input || !("on" in out) || !("end" in input)) { abort(); return; }
    let pending = "", phase = 0;
    const ready = Promise.withResolvers<boolean>(), armed = Promise.withResolvers<boolean>();
    const fail = () => { ready.resolve(false); armed.resolve(false); };
    child.once("error", fail);child.once("exit", fail);out.on("error", fail);out.once("end", fail);input.on("error", fail);
    out.on("data", (chunk: Buffer) => {
      pending += chunk.toString("utf8");
      if (pending.length > 512) { fail(); return; }
      for (let at = pending.indexOf("\n"); at >= 0; at = pending.indexOf("\n")) {
        let row: { pid?: unknown; code?: unknown; phase?: unknown };
        try { row=JSON.parse(pending.slice(0,at)); } catch { fail(); return; }
        pending=pending.slice(at+1);
        if (row?.pid !== child.pid || row.code !== request.code || row.phase !== (phase === 0 ? "ready" : "armed") || ++phase > 2) { fail(); return; }
        if (phase === 1) ready.resolve(true);
        else { armed.resolve(true); out.destroy(); }
      }
    });
    if (!await untilStopped(ready.promise, signal) || !child.pid || !alive()) return;
    const pid = child.pid, start = wardenProcessStartV1(pid), birth = readProcessStartV1(pid);
    if (!start || typeof birth !== "number") return;
    return {
      pid,start,code:request.code,alive:()=>alive()&&readProcessStartV1(pid)===birth,
      arm:()=>{input.end("arm\n");return armed.promise;},
    };
  } finally { closeSync(log); }
}

/** 🪪️ Allows explicit same-user recovery in the canonical host directory only. */
export async function runExplicitHostWardenRecoveryV1(argv: readonly string[], signal: AbortSignal): Promise<RecoveryResult> {
  const [pidText,start,previousCode,code] = argv;
  if (!supported() || argv.length !== 4 || !pidText || !/^[1-9]\d*$/u.test(pidText) || !start || start.length > 128 ||
      !previousCode || !code || !codeOf(previousCode) || !codeOf(code)) return "refused";
  const pid=Number(pidText),owner={pid,start,code:previousCode};
  if (!Number.isSafeInteger(pid) || pid < 2 || pid === process.pid || pid === process.ppid) return "refused";
  try {
    const directory=canonicalDirectory(),guard=preparePersistentPhysicalLockV1(join(directory,"recovery.guard"));
    try {
      if (!guard.tryLock("exclusive")) return "refused";
      const birth=readProcessStartV1(pid);
      if (typeof birth !== "number" || !executesWarden(pid)) return "refused";
      return await recoverHostWardenV1({ owner, code, signal }, {
        now:()=>performance.now(),source:hostWardenCodeDigestV1,owner:()=>liveOwner(directory),
        stage:(request,stop)=>stageHostWardenRecoveryV1(request,directory,stop),
        release:target=>readProcessStartV1(target.pid)===birth&&sendRecordedSignalV1(target.pid,"SIGTERM","explicit Warden handover",undefined,(id,name)=>{
          if(hostWardenCodeDigestV1()!==code||!executesWarden(id)||!sameOwner(liveOwner(directory),target)||readProcessStartV1(id)!==birth)throw Error("Warden ownership moved");
          process.kill(id,name);
        }),
        sleep:(milliseconds,stop)=>sleep(milliseconds,undefined,{signal:stop}),
      });
    } finally { guard.close(); }
  } catch { return "refused"; }
}

/** 🚦️ Holds a recovery candidate outside the regular lock path until the exact predecessor is gone. */
export async function awaitHostWardenRecoveryV1(input: string, signal: AbortSignal): Promise<LiveOwner["mode"] | undefined> {
  if (!supported() || input.length > 512) return;
  const stop=AbortSignal.any([signal,AbortSignal.timeout(policy.handoverWaitMilliseconds)]);
  try {
    const request=JSON.parse(input) as Omit<Recovery,"signal">&{mode:LiveOwner["mode"]};
    const directory=canonicalDirectory(),lock=join(directory,policy.lockFile);
    if (!request.owner || !codeOf(request.code) || request.mode!=="observe"&&request.mode!=="enforce" ||
        hostWardenCodeDigestV1()!==request.code||!sameOwner(liveOwner(directory),request.owner))return;
    const birth=readProcessStartV1(request.owner.pid);
    if(typeof birth!=="number")return;
    const ack=(phase:"ready"|"armed")=>writeSync(3,JSON.stringify({pid:process.pid,code:request.code,phase})+"\n");
    ack("ready");
    const control=createReadStream("",{fd:4,autoClose:true,signal:stop,highWaterMark:8});
    let command="";
    for await(const chunk of control){command+=String(chunk);if(command.length>4)return;}
    if(command!=="arm\n"||hostWardenCodeDigestV1()!==request.code||!sameOwner(liveOwner(directory),request.owner))return;
    ack("armed");closeSync(3);
    while(!stop.aborted){
      const recorded=readOwned(lock,1024) as Pick<Owner,"pid"|"start">|undefined;
      if(recorded&&!(recorded.pid===request.owner.pid&&recorded.start===request.owner.start))return;
      const current=readProcessStartV1(request.owner.pid);
      if(current==="gone"&&!existsSync(lock)&&hostWardenCodeDigestV1()===request.code)return request.mode;
      if(typeof current==="number"&&current!==birth)return;
      await sleep(100,undefined,{signal:stop});
    }
  } catch {}
}
