import {existsSync, readdirSync, readFileSync} from "node:fs";
import {dirname, join} from "node:path";
import {fileURLToPath} from "node:url";

const ORIGIN = /^[a-z0-9][a-z0-9-]{0,39}$/u, DEVICE = /^shelly[a-z0-9]+-[a-f0-9]{12}$/u;
const PLUGS = join(dirname(fileURLToPath(import.meta.url)), "🔣️plugs.json");

const readJson = file => {
  try {return JSON.parse(readFileSync(file, "utf8"));} catch {return null;}
};

const validEvidence = evidence => evidence === undefined || (evidence !== null && typeof evidence === "object" && !Array.isArray(evidence) && (evidence.method === "declared" || evidence.method === "pulse" || evidence.method === "correlation") && Number.isInteger(evidence.atMs) && evidence.atMs >= 0 && Object.keys(evidence).every(key => ["method", "atMs", "deltaWatts", "secondDeltaWatts", "r", "secondR", "samples"].includes(key)) && ["deltaWatts", "secondDeltaWatts", "r", "secondR"].every(key => evidence[key] === undefined || Number.isFinite(evidence[key])) && (evidence.samples === undefined || (Number.isInteger(evidence.samples) && evidence.samples >= 0)));

/** 🔌️ The declared origin to outlet bindings, validated by hand against `🧬️plugs.json`. */
export function readPlugBindingsV1(file = PLUGS) {
  const value = JSON.parse(readFileSync(file, "utf8"));
  if (value?.version !== 1 || typeof value.plugs !== "object" || value.plugs === null) throw new Error("invalid plug bindings: version or plugs");
  for (const [origin, plug] of Object.entries(value.plugs)) {
    const ok = ORIGIN.test(origin) && plug && typeof plug.device === "string" && DEVICE.test(plug.device) && Number.isInteger(plug.switch) && plug.switch >= 0 && plug.switch <= 15 && typeof plug.label === "string" && plug.label.length > 0 && validEvidence(plug.evidence);
    if (!ok) throw new Error(`invalid plug binding: ${origin}`);
  }
  return value;
}

/** 🔭️ The observer snapshots `<origin>.json` and the advisory calibration reports of a store, newest first per outlet. */
const readStore = directory => {
  const names = existsSync(directory) ? readdirSync(directory) : [];
  const snapshots = names.filter(name => name.endsWith(".json") && name !== "inventory.json" && !name.startsWith("._")).map(name => readJson(join(directory, name))).filter(row => row && ORIGIN.test(row.observer ?? "") && Number.isFinite(row.at) && row.outlets && typeof row.outlets === "object");
  const reports = names.filter(name => name.endsWith(".calibration") && !name.startsWith("._")).map(name => readJson(join(directory, name))).filter(row => row && Array.isArray(row.outlets) && Number.isFinite(row.toMs));
  return {snapshots, reports, inventory: readJson(join(directory, "inventory.json"))?.outlets ?? []};
};

const split = key => {
  const at = key.lastIndexOf(".");
  return [key.slice(0, at), Number(key.slice(at + 1))];
};

/** 📊️ The power per outlet and per origin from the fleet store, read only: `{storeRoot, nowMs, staleMs, plugs}`. A declared binding wins over an unambiguous advisory calibration candidate. */
export function readFleetPowerV1({storeRoot, nowMs = Date.now(), staleMs = 60000, plugs = PLUGS}) {
  const {snapshots, reports, inventory} = readStore(join(storeRoot, "v1", "fleet", "power"));
  const named = new Map(inventory.map(row => [`${row.id}.${row.channel}`, row]));
  const latest = new Map();
  for (const snapshot of snapshots) for (const [key, row] of Object.entries(snapshot.outlets)) {
    if (!Number.isFinite(row?.at) || !Number.isFinite(row.watts) || typeof row.on !== "boolean") continue;
    if (!latest.has(key) || latest.get(key).at < row.at) latest.set(key, {...row, observer: snapshot.observer});
  }
  const owner = new Map(), claimed = new Map();
  const bindings = existsSync(plugs) ? readPlugBindingsV1(plugs).plugs : {};
  for (const [origin, plug] of Object.entries(bindings)) {
    owner.set(`${plug.device}.${plug.switch}`, [origin, "binding"]);
    claimed.set(origin, "binding");
  }
  const freshest = new Map();
  for (const report of reports) for (const row of report.outlets) if (row.status === "candidate" && row.candidates?.[0] && (!freshest.has(row.outlet) || freshest.get(row.outlet).toMs < report.toMs)) freshest.set(row.outlet, {toMs: report.toMs, worker: row.candidates[0].worker});
  const votes = new Map();
  for (const {worker} of freshest.values()) votes.set(worker, (votes.get(worker) ?? 0) + 1);
  for (const [key, {worker}] of [...freshest].sort(([left], [right]) => left.localeCompare(right))) {
    if (owner.has(key) || claimed.has(worker) || votes.get(worker) !== 1 || !ORIGIN.test(worker)) continue;
    owner.set(key, [worker, "calibration"]);
    claimed.set(worker, "calibration");
  }
  const outlets = [], machines = {};
  for (const [key, row] of [...latest].sort(([left], [right]) => left.localeCompare(right))) {
    const [device, channel] = split(key), [origin, source] = owner.get(key) ?? [null, null], info = named.get(key);
    outlets.push({device, channel, label: info?.name ?? null, host: info?.host ?? null, on: row.on, watts: row.watts, atMs: row.at, observer: row.observer, origin});
    if (origin) machines[origin] = {device, channel, label: info?.name ?? bindings[origin]?.label ?? null, on: row.on, watts: row.watts, atMs: row.at, source};
  }
  const observers = snapshots.map(row => ({origin: row.observer, atMs: row.at, fresh: nowMs - row.at <= staleMs})).sort((left, right) => left.origin.localeCompare(right.origin));
  return {version: 1, observedAtMs: nowMs, observers, outlets, machines};
}
