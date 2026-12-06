import { fstatSync, readSync } from "node:fs";

/** 🛡️ Keeps diagnostic selectors out of a canonical launch. */
export function launchEnvironment(parent) {
  const excluded = new Set(["SEMIO_PLUGIN_CATALOG", "SEMIO_DEV_SERVE_INSTANCE_ROOT", "SEMIO_PLAYGROUND_SESSION_OUTPUT_ROOT", "SEMIO_RUNTIME_DIAGNOSTICS", "SEMIO_WORKSPACE_ROOT_PATH", "SEMIO_WGPU_COMPOSITION_PATH", "S_OS_PORT", "S_DATA_DIR", "S_HUB_URL", "S_LOCAL_ONLY"]);
  return Object.fromEntries(Object.entries(parent).filter(([key]) => !key.startsWith("SEMIO_PROBE_") && !excluded.has(key)));
}

/** 🌳️ Accepts only the sole listener inside the pinned live launch ancestry. */
export function ownedListener(pids, chain, root, currentRoot, listener, after) {
  if (pids.length !== 1 || !listener || pids[0] !== listener.pid || !currentRoot ||
      currentRoot.pid !== root.pid || currentRoot.startMs !== root.startMs || listener.startMs < after - 1000 ||
      !chain.some(row => row.pid === root.pid)) throw Error("Listener is not owned by the fresh canonical launch");
  return listener.pid;
}

/** 🪪️ Binds a leased React server to the exact fresh launch and its ancestry. */
export function ownedReactLease(root,currentRoot,selected,chain,after) {
 if(!root || !Number.isSafeInteger(root.pid) || root.pid<=0 || !Number.isSafeInteger(root.startMs) || !Number.isSafeInteger(after) || after<=0 || root.startMs<after-1000 || !selected || selected.lease?.pid!==selected.process?.pid) throw Error("Fresh React launch and lease required");
 ownedListener([selected.lease.pid],chain,root,currentRoot,selected.process,after);
 return selected;
}

/** 👁️ Aborts only the probe when its attached React launch or lease loses authority. */
export async function watchReactProbe(child,check,stop,interval=1000,signal) {
 let timer;
 let abort;
 const lost=new Promise((_,reject)=>{abort=()=>reject(Error("React probe cancelled"));if(signal?.aborted)abort();else signal?.addEventListener("abort",abort,{once:true});timer=setInterval(()=>{try{check();}catch(error){reject(error);}},interval);});
 try{const exit=await Promise.race([child.exited,lost]);check();if(signal?.aborted)throw Error("React probe cancelled");return exit;}
 catch(error){await stop();throw error;}
 finally{clearInterval(timer);signal?.removeEventListener("abort",abort);}
}

/** 🎛️ Selects the acceptance phases and optional owned WGPU serve. */
export function mountedOptions(args) {
  let seconds, wgpuOnly = false, keepServing = false, wgpuSourceCut, wgpuBuildSeconds;
  for (const arg of args) {
    if (arg === "--wgpu-only" && !wgpuOnly) wgpuOnly = true;
    else if (arg === "--keep-serving" && !keepServing) keepServing = true;
    else if (wgpuSourceCut === undefined && (arg === "--wgpu-source-cut" || /^--wgpu-source-cut=[0-9a-f]{64}$/u.test(arg))) wgpuSourceCut = arg === "--wgpu-source-cut" ? true : arg.slice(18);
    else if (wgpuBuildSeconds === undefined && /^--wgpu-build-seconds=[0-9]+$/u.test(arg)) wgpuBuildSeconds = Number(arg.slice(21));
    else if (/^[0-9]+$/u.test(arg) && seconds === undefined) seconds = Number(arg);
    else throw Error("Usage: mounted-acceptance.ts [deadline-seconds] [--wgpu-only [--keep-serving] [--wgpu-source-cut[=<digest>]]] [--wgpu-build-seconds=<seconds>]");
  }
  seconds ??= 10800;
  if (!Number.isSafeInteger(seconds) || seconds < 1 || seconds > 21600 || wgpuBuildSeconds !== undefined && (!Number.isSafeInteger(wgpuBuildSeconds) || wgpuBuildSeconds < 1 || wgpuBuildSeconds > 86400) || (keepServing || wgpuSourceCut !== undefined) && !wgpuOnly) throw Error("Invalid mounted acceptance options");
  return {seconds,wgpuOnly,keepServing,...wgpuSourceCut === undefined ? {} : {wgpuSourceCut},...wgpuBuildSeconds === undefined ? {} : {wgpuBuildSeconds}};
}

/** ⏱️ Keeps the optional build window separate from checks after listener readiness. */
export function mountedDeadlinesV1(after, seconds, buildSeconds, readyAt) {
  return { readiness: after + (buildSeconds ?? seconds) * 1000, checks: buildSeconds === undefined || readyAt === undefined ? after + seconds * 1000 : readyAt + seconds * 1000 };
}

/** 📸️ Forwards the admitted cut to the canonical WGPU command. */
export function mountedWgpuCutArguments(cut) {
 if(cut===undefined)return [];
 if(cut===true)return ["--source-cut"];
 if(typeof cut!=="string"||!/^[0-9a-f]{64}$/u.test(cut))throw Error("Exact WGPU source cut required");
 return ["--source-cut="+cut];
}

/** ⏳️ Holds ownership until cancellation or a server failure. */
export async function holdMountedServer(cancelled, server) {
  if (server.failure()) throw Error(server.failure());
  await Promise.race([cancelled,server.gone.then(message=>{throw Error(message);})]);
}

/** 📜️ Reads each appended byte once while waiting for the owned WGPU readiness marker. */
export function scanMountedReadyLog(file) {
  const marker = "WGPU browser ready:";
  const buffer = Buffer.allocUnsafe(64 * 1024);
  let offset = 0, observedSize = 0, tail = "", ready = false;
  return () => {
    const { size } = fstatSync(file);
    if (size < observedSize) throw Error("Owned WGPU log was truncated");
    observedSize = size;
    while (!ready && offset < size) {
      const length = readSync(file, buffer, 0, Math.min(buffer.length, size - offset), offset);
      if (length === 0) break;
      offset += length;
      const text = tail + buffer.toString("latin1", 0, length);
      ready = text.includes(marker);
      tail = text.slice(1 - marker.length);
    }
    return ready;
  };
}
