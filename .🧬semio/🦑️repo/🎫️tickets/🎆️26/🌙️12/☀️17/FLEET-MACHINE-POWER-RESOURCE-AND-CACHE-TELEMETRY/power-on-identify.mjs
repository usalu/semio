import {readFileSync, readdirSync, statSync} from "node:fs";
import {join} from "node:path";

/** 💡️ Identifies which fleet machine sits behind a switched-off outlet: switches ONE outlet on (never off unless it was off and nothing draws power behind it), waits for power draw, then for an origin of the candidate list whose readiness record (`ready.json`) or memory record starts updating, and prints the pairing. With `cycle`, an outlet that is on but has drawn no power for 30 s is switched off for 10 s and on again, so a shut-down machine set to start after a power loss boots; an outlet that draws power is never touched. Usage: `power-on-identify.mjs <ip> <channel> <origin,origin,...> [cycle]`. */
const [ip, channel, list, mode] = process.argv.slice(2), candidates = list.split(",");
const ORIGINS = "/Users/Shared/semio-store/v1/origins";
const rpc = async (method, query) => (await fetch(`http://${ip}/rpc/${method}?${query}`, {signal: AbortSignal.timeout(3000)})).json();
const mtime = origin => Math.max(0, ...["ready.json", "memory.json", "attest.json"].map(name => {try {return statSync(join(ORIGINS, origin, name)).mtimeMs;} catch {return 0;}}));
const sleep = ms => new Promise(done => setTimeout(done, ms));
const before = await rpc("Switch.GetStatus", `id=${channel}`);
const baseline = Object.fromEntries(candidates.map(origin => [origin, mtime(origin)]));
const result = {ip, channel: Number(channel), wasOn: before.output, origin: null, peakWatts: 0, restoredOff: false};
if (!before.output) await rpc("Switch.Set", `id=${channel}&on=true`);
else if (mode === "cycle") {
  for (let check = 0; check < 6; check++) {if (((await rpc("Switch.GetStatus", `id=${channel}`)).apower ?? 1) > 0) {process.stdout.write(`${JSON.stringify({...result, refused: "draws power"})}\n`); process.exit(0);} await sleep(5000);}
  await rpc("Switch.Set", `id=${channel}&on=false`);
  await sleep(10000);
  await rpc("Switch.Set", `id=${channel}&on=true`);
}
else {process.stdout.write(`${JSON.stringify({...result, refused: "already on"})}\n`); process.exit(0);}
const started = Date.now();
while (Date.now() - started < 600000) {
  await sleep(10000);
  const status = await rpc("Switch.GetStatus", `id=${channel}`);
  result.peakWatts = Math.max(result.peakWatts, status.apower ?? 0);
  const alive = candidates.filter(origin => mtime(origin) > Math.max(baseline[origin], started));
  if (alive.length === 1) {result.origin = alive[0]; break;}
  if (Date.now() - started > 180000 && result.peakWatts < 2) {
    if (!before.output) {await rpc("Switch.Set", `id=${channel}&on=false`); result.restoredOff = true;}
    break;
  }
}
result.seconds = Math.round((Date.now() - started) / 1000);
process.stdout.write(`${JSON.stringify(result)}\n`);
