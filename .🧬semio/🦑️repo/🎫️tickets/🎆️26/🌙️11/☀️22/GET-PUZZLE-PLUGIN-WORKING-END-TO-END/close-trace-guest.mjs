import { readFileSync, writeFileSync } from "node:fs";

const [source, target, mode] = process.argv.slice(2);
const bridge = readFileSync(source, "utf8");
if (mode === "ledger") {
  const receive = 'const call = await reactor[method](originalContextBudgetWit(turn));';
  if (!bridge.includes(receive)) throw Error("Missing generated bridge context receiver");
  writeFileSync(target, bridge.replace("async function receiveContext(method) {", "const closeLedger = [];\n  async function receiveContext(method) {").replace(receive, `${receive}
    if (method === "closeActorContext") {
      const { copiedItems, copiedBytes, retainedCapacityBytes, releasedBytes } = call.spent;
      closeLedger.push([copiedItems, copiedBytes, retainedCapacityBytes, releasedBytes, call.workUnitsSpent].map(String));
      if (call.complete || call.blocked || closeLedger.at(-1).every(value => value === "0")) console.error("CLOSE_LEDGER " + JSON.stringify(closeLedger));
    }`));
  process.exit(0);
}
const guard = "if (call.blocked || (call.spent.copiedItems === 0n && call.spent.copiedBytes === 0n && call.spent.retainedCapacityBytes === 0n && call.spent.releasedBytes === 0n)) return { operation: originalSource.operation, generation: originalSource.generation, sourceClosed: false };";
if (!bridge.includes(guard)) throw Error("Missing generated bridge close guard");
if (mode === "retry") {
  const first = 'if (jobsStarted) await fundedJob(undefined, (funds) => funds.close(jobs), true);';
  if (!bridge.includes(first)) throw Error("Missing generated bridge job close guard");
  writeFileSync(target, bridge.replace(first, `${first}\n      let stalled = 0, pending = 0, recovered = 0;`).replace(guard, `
        if (call.blocked) console.error("[BLOCKED CLOSE]", { stalled, pending, recovered, call });
        else if (call.workUnitsSpent !== 0n || Object.values(call.spent).some(value => value !== 0n)) {
          if (stalled) { recovered += 1; console.error("[RESUMED CLOSE]", { stalled, pending, recovered, call }); }
          stalled = 0;
          continue;
        } else if (++stalled < 64 && ++pending < 1600) continue;
        console.error("[FINAL CLOSE STOP]", { stalled, pending, recovered, call });
        return { operation: originalSource.operation, generation: originalSource.generation, sourceClosed: false };`));
  process.exit(0);
}
if (mode === "profile") {
  writeFileSync(target, bridge.replace(guard, `if (call.blocked || Object.values(call.spent).every(value => value === 0n)) {
          const { Session } = await import("node:inspector/promises");
          const { writeFile } = await import("node:fs/promises");
          const session = new Session();
          session.connect();
          try {
            await session.post("Profiler.enable");
            await session.post("Profiler.setSamplingInterval", { interval: 50 });
            await session.post("Profiler.start");
            for (let attempt = 0; attempt < 1600; attempt += 1) {
              const next = await receiveContext("closeActorContext");
              if (next.complete || next.blocked || next.workUnitsSpent !== 0n || Object.values(next.spent).some(value => value !== 0n)) throw Error("The profiled close stopped being a zero-work reply");
            }
            const result = await session.post("Profiler.stop");
            await writeFile(new URL("./close-stall.cpuprofile", import.meta.url), JSON.stringify(result.profile));
          } finally { session.disconnect(); }
          return { operation: originalSource.operation, generation: originalSource.generation, sourceClosed: false };
        }`));
  process.exit(0);
}
writeFileSync(target, bridge.replace(guard, `if (call.blocked || Object.values(call.spent).every(value => value === 0n)) {
          console.log("BEGIN_STALLED_CLOSE");
          try { await receiveContext("closeActorContext"); }
          finally { console.log("END_STALLED_CLOSE"); }
          return { operation: originalSource.operation, generation: originalSource.generation, sourceClosed: false };
        }`));
