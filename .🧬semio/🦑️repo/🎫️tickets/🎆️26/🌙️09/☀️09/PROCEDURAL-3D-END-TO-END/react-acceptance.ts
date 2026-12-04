/** 🔗️ Starts the existing React acceptance probes for one live canonical dev launch. */
import { isAbsolute, join, resolve } from "node:path";
import {spawn} from "node:child_process";
import { processIdentityOfV1, readProcessStartV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import { systemAncestryV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🪪️agent-sessions/🟦️.ts";
import { canonicalReactInput, canonicalReactLease, recordedReactCuts } from "./🔍️canonical-react-lease.mjs";
import { deadlineMs, runId } from "./🔍️watch-evidence.mjs";
import { ownedReactLease, watchReactProbe } from "./🔍️mounted-launch-policy.mjs";
import {stopMountedChild} from "./🔍️mounted-cleanup.ts";

const [pidText, logPath, lowerBound, cutRequest, run] = Bun.argv.slice(2);
const pid = Number(pidText);
const start = Number(lowerBound);
if (!Number.isSafeInteger(pid) || pid <= 0 || !isAbsolute(logPath ?? "") || resolve(logPath) !== logPath ||
    !Number.isSafeInteger(start) || start <= 0 || (!["auto", "live"].includes(cutRequest) && !/^[a-f0-9]{64}$/u.test(cutRequest ?? ""))) {
  throw Error("Expected launch PID, absolute log path, epoch-ms lower bound, source digest, live or auto, and unique run ID");
}
const identity = processIdentityOfV1(pid);
if (!identity || identity.startMs < start - 1000) throw Error("Expected fresh dev launch is no longer live");
const id = runId(run);
const deadline = Date.now() + deadlineMs(process.env.SEMIO_PROBE_DEADLINE);

console.log(`Waiting for generation3d React serving lease for launch PID ${pid} and source ${cutRequest}`);
while (Date.now() < deadline) {
  const active = readProcessStartV1(pid);
  if (active === "gone" || (typeof active === "number" && active !== identity.startMs)) {
    throw Error("Expected dev launch exited before serving");
  }
  const log = Bun.file(logPath);
  const size = log.size;
  if (active !== "unknown" && size > 0) {
    const tail = await log.slice(Math.max(0, size - 32768), size).text();
    const served = [...tail.matchAll(/^\[dev\] serving generation3d for agent (\S+) at \S+\r?$/gmu)].at(-1);
    if (served) {
      const cuts = cutRequest === "auto" ? recordedReactCuts(await log.text()) : [cutRequest];
      for (const cut of cuts) {
        const probe = {
          SEMIO_PROBE_OWNER: served[1],
          SEMIO_PROBE_SERVE_LOG: logPath,
          SEMIO_PROBE_SERVE_AFTER: lowerBound,
          SEMIO_PROBE_SOURCE_CUT: cut,
          SEMIO_PROBE_RUN_ID: id,
          SEMIO_PROBE_DEADLINE: String(Math.max(1, (deadline - Date.now()) / 1000)),
        };
        const selected = canonicalReactLease(process.cwd(), canonicalReactInput(probe));
        if (!selected) continue;
        const check = () => {
          const current = canonicalReactLease(process.cwd(),canonicalReactInput(probe),selected);
          if(!current) throw Error("React serving lease disappeared");
          ownedReactLease(identity,processIdentityOfV1(pid),current,systemAncestryV1(process.platform,current.lease.pid,64),start);
        };
        check();
        console.log(`Accepted live lease for ${selected.lease.origin} and source ${cut}`);
        for (const script of ["🔍️canonical-react-watch.ts", "🔍️canonical-react-journey-watch.ts"]) {
          check();
          const child = spawn("repo",["tools", "exec", "--light", "bun", "--", join(import.meta.dir, script)], {env:{...process.env,...probe},stdio:"inherit"});
          const exited=new Promise<number>((resolve,reject)=>{child.once("error",reject);child.once("exit",code=>resolve(code??1));});
          const controller=new AbortController(),cancel=()=>controller.abort();process.once("SIGINT",cancel);process.once("SIGTERM",cancel);
          let exit:number;try{exit=await watchReactProbe({exited},check,()=>stopMountedChild(child),1000,controller.signal);}finally{process.removeListener("SIGINT",cancel);process.removeListener("SIGTERM",cancel);}
          if (exit !== 0) process.exit(exit);
          check();
        }
        process.exit(0);
      }
    }
  }
  await Bun.sleep(Math.min(5000, Math.max(1, deadline - Date.now())));
}
throw Error("Expected canonical dev launch did not serve before the acceptance deadline");
