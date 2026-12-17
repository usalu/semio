import {spawn} from "node:child_process";
import {appendFileSync, mkdirSync, readFileSync} from "node:fs";
import {homedir} from "node:os";
import {dirname, join} from "node:path";
import {fileURLToPath} from "node:url";

/** 🔒️ Lock-in pulse binding: alternates `cycles` windows of gate load (`collect` and `status` calls on one origin) and idle while reading every candidate outlet once a second (read-only), then ranks outlets by the t statistic of on-window minus off-window power. Usage: `pulse-lockin.mjs <origin> [cycles=6] [windowSeconds=40]`. */
const HERE = dirname(fileURLToPath(import.meta.url)), OUT = join(HERE, "🗑️generated");
const DEVICES = {"shellypstripg4-d885acec7c04": ["192.168.178.159", 4], "shellypstripg4-e8f60a63969c": ["192.168.178.129", 4], "shellypstripg4-d885aced6718": ["192.168.178.181", 4], "shellypstripg4-d885acf15258": ["192.168.178.145", 4], "shellypstripg4-e8f60a6396c8": ["192.168.178.155", 4]};
const DECLARED = new Set((process.env.PULSE_BOUND ?? "").split(",").filter(Boolean));
const MESH = join(homedir(), "Library", "Application Support", "semio", "fleet", "mesh"), RUNTIME = readFileSync(join(MESH, "runtime"), "utf8").trim();
const [origin, cycles = "6", windowSeconds = "40"] = process.argv.slice(2);
const keys = Object.entries(DEVICES).flatMap(([device, [, count]]) => Array.from({length: count}, (_, channel) => `${device}.${channel}`)).filter(key => !DECLARED.has(key));
const sleep = ms => new Promise(done => setTimeout(done, ms));
const read = async key => {const at = key.lastIndexOf("."); try {const answer = await (await fetch(`http://${DEVICES[key.slice(0, at)][0]}/rpc/Switch.GetStatus?id=${key.slice(at + 1)}`, {signal: AbortSignal.timeout(900)})).json(); return answer.output ? answer.apower : null;} catch {return null;}};
const samples = Object.fromEntries(keys.map(key => [key, {on: [], off: []}]));
let phase = "off", running = true;
const sampler = (async () => {while (running) {const started = Date.now(), values = await Promise.all(keys.map(read)); keys.forEach((key, index) => {if (typeof values[index] === "number") samples[key][phase].push(values[index]);}); await sleep(Math.max(0, 1000 - (Date.now() - started)));}})();
const loaders = [];
const load = () => {for (const verb of ["collect", "status", "status", "collect"]) {const loop = {stop: false}; loaders.push(loop); (async () => {while (!loop.stop) await new Promise(done => {const child = spawn(RUNTIME, [join(MESH, "mesh.mjs"), "call", origin, verb], {stdio: "ignore"}); child.on("exit", done); child.on("error", done);});})();}};
const quiet = () => {for (const loop of loaders.splice(0)) loop.stop = true;};
await sleep(Number(windowSeconds) * 1000);
for (let cycle = 0; cycle < Number(cycles); cycle++) {
  phase = "on"; load(); await sleep(Number(windowSeconds) * 1000);
  quiet(); phase = "off"; await sleep(Number(windowSeconds) * 1000);
}
running = false; await sampler;
const stats = values => {const mean = values.reduce((sum, value) => sum + value, 0) / (values.length || 1); return {mean, variance: values.reduce((sum, value) => sum + (value - mean) ** 2, 0) / Math.max(1, values.length - 1), n: values.length};};
const ranked = keys.map(key => {const on = stats(samples[key].on), off = stats(samples[key].off); const delta = on.mean - off.mean; return {key, delta, t: delta / Math.sqrt(on.variance / Math.max(1, on.n) + off.variance / Math.max(1, off.n) || 1e-9), on: on.n, off: off.n};}).filter(row => row.on > 10 && row.off > 10).sort((left, right) => right.t - left.t);
const [best, second] = ranked;
const accepted = best !== undefined && best.t >= 6 && best.delta >= 3 && (second === undefined || best.t >= 2 * Math.max(second.t, 1));
mkdirSync(OUT, {recursive: true});
const result = {origin, atMs: Date.now(), accepted, best, second, top: ranked.slice(0, 5)};
appendFileSync(join(OUT, "lockin.jsonl"), `${JSON.stringify(result)}\n`);
process.stdout.write(`${JSON.stringify(result)}\n`);
process.exit(0);
