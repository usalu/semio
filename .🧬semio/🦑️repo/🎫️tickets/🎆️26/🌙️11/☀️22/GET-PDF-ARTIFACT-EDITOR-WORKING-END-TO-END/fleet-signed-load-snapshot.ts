import { resolve } from "node:path";
const file = resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚢️status/🟦️.ts");
const { readRemoteExecutionFleetLoadV1 } = await import(file);
const result = await readRemoteExecutionFleetLoadV1({ root: process.cwd(), environment: process.env, timeoutMilliseconds: 5000 });
if (!result) throw Error("No scheduler endpoint");
console.log(JSON.stringify({
  expireSeconds: result.table.expireSeconds,
  machines: result.table.machines.map((row: any) => ({
    origin: row.origin, headroom: row.headroom, ageSeconds: row.ageSeconds,
    worker: row.worker.state, freeMegabytes: row.freeMegabytes,
    code: row.code ?? null, platform: row.platform.key,
    workerReason: row.worker.why?.code ?? null, claimable: row.claim?.claimable ?? null,
    cooldowns: (row.claim?.cooldowns ?? []).map(({ cause, scope, secondsLeft }: Readonly<{ cause: string; scope: string; secondsLeft: number }>) => ({ cause, scope, secondsLeft })),
  })),
}));
