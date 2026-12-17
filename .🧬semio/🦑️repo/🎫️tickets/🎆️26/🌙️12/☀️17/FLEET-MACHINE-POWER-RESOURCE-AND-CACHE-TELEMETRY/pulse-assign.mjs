import {readFileSync, writeFileSync} from "node:fs";
import {dirname, join} from "node:path";
import {fileURLToPath} from "node:url";

/** 🧩️ Joint one-to-one assignment of workers to outlets from `🗑️generated/correlation.json` (written by `pulse-correlate.mjs correlate`): pairs are taken greedily by descending r; a pair is accepted when r ≥ `minimum` and r exceeds the worker's best other outlet by `margin` (thresholds from the calibrated pairs: true 0.34–0.76, wrong ≤ 0.23). With `--write`, accepted pairs are written into the bindings file with correlation evidence. Usage: `pulse-assign.mjs [minimum=0.6] [margin=0.3] [--write]`. */
const HERE = dirname(fileURLToPath(import.meta.url));
const PLUGS = join(HERE, "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status/🔌️power/🔣️plugs.json");
const DEVICES = {"shellypstripg4-d885acec7c04": "192.168.178.159", "shellypstripg4-e8f60a63969c": "192.168.178.129", "shellypstripg4-d885aced6718": "192.168.178.181", "shellypstripg4-d885acf15258": "192.168.178.145", "shellypstripg4-e8f60a6396c8": "192.168.178.155"};
const args = process.argv.slice(2), write = args.includes("--write"), [minimum = 0.6, margin = 0.3] = args.filter(arg => !arg.startsWith("--")).map(Number);
const data = JSON.parse(readFileSync(join(HERE, "🗑️generated", process.env.PULSE_CORRELATION ?? "correlation.json"), "utf8"));
const declared = JSON.parse(readFileSync(PLUGS, "utf8")).plugs;
const taken = new Set(Object.entries(declared).filter(([, binding]) => binding.evidence?.method !== "correlation").map(([, binding]) => `${binding.device}.${binding.switch}`));
const fixed = new Set(Object.entries(declared).filter(([, binding]) => binding.evidence?.method !== "correlation").map(([origin]) => origin));
const pairs = Object.entries(data.r).filter(([worker]) => !fixed.has(worker) && data.measurable[worker]?.fresh).flatMap(([worker, row]) => Object.entries(row).filter(([outlet, cell]) => cell.r !== null && !taken.has(outlet) && data.power[outlet]?.on).map(([outlet, cell]) => ({worker, outlet, r: cell.r, n: cell.n}))).sort((left, right) => right.r - left.r);
const best = new Map(), assigned = [], usedWorkers = new Set(), usedOutlets = new Set();
for (const pair of pairs) {
  if (usedWorkers.has(pair.worker) || usedOutlets.has(pair.outlet)) continue;
  const second = Math.max(-1, ...pairs.filter(other => other.worker === pair.worker && other.outlet !== pair.outlet).map(other => other.r));
  usedWorkers.add(pair.worker); usedOutlets.add(pair.outlet);
  assigned.push({...pair, second, accepted: pair.r >= minimum && pair.r - second >= margin});
}
const label = async outlet => {const at = outlet.lastIndexOf("."); try {return (await (await fetch(`http://${DEVICES[outlet.slice(0, at)]}/rpc/Shelly.GetConfig`, {signal: AbortSignal.timeout(3000)})).json())[`switch:${outlet.slice(at + 1)}`]?.name ?? null;} catch {return null;}};
if (write) {
  const file = JSON.parse(readFileSync(PLUGS, "utf8"));
  for (const pair of assigned.filter(row => row.accepted)) {
    const at = pair.outlet.lastIndexOf(".");
    file.plugs[pair.worker] = {device: pair.outlet.slice(0, at), switch: Number(pair.outlet.slice(at + 1)), label: await label(pair.outlet), evidence: {method: "correlation", atMs: Date.now(), r: Math.round(pair.r * 100) / 100, secondR: Math.round(pair.second * 100) / 100, samples: pair.n}};
  }
  writeFileSync(PLUGS, `${JSON.stringify(file, null, 2)}\n`);
}
process.stdout.write(`${JSON.stringify({windowS: Math.round((data.end - data.start) / 1000), assigned}, null, 1)}\n`);
