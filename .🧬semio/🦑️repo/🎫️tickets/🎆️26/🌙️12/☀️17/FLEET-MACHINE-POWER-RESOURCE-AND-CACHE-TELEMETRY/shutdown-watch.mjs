import {spawn} from "node:child_process";
import {appendFileSync, mkdirSync, readFileSync, readdirSync, statSync} from "node:fs";
import {join} from "node:path";

/** 🔦️ Maps machines to Shelly outlets while a human shuts the machines down one at a time: polls every outlet's watts and pings every machine's roster addresses; when an outlet that drew power falls to standby and stays there, it pairs the outlet with the machine that stopped answering, switches that outlet off (never one that draws power, never a protected device), checks for 20 s that no other outlet or machine went down, switches it on again and waits for the machine to boot and answer. Machines that go down without any outlet falling are reported as unmetered; outlets that fall without a machine going down as unknown loads. Events go as JSON lines to `<out>` and as text to stdout. Usage: `shutdown-watch.mjs <out.jsonl> [protected-origin,...]`. See `fleet-machine-telemetry-2026-12-17.md`. */
const [out, protectedList = "g1-m04,g1-m05,g1-m12,g1-server"] = process.argv.slice(2);
const STORE = "/Users/Shared/semio-store/v1", PROTECTED = new Set(protectedList.split(","));
const PROTECTED_DEVICES = new Set(["shellyplugmg3-083af2d66674", "shellyplugmg3-083af2d66420", "shellyplugmg3-b81f3f53aa58"]);
const ON_WATTS = 2, OFF_WATTS = 1, OFF_HOLD_MS = 15000, DOWN_POLLS = 3, PAIR_WINDOW_MS = 240000, CUT_MS = 20000, BOOT_MS = 420000;
const sleep = ms => new Promise(done => setTimeout(done, ms));
const log = (kind, fields) => {const row = {kind, atMs: Date.now(), ...fields}; appendFileSync(out, `${JSON.stringify(row)}\n`); process.stdout.write(`${new Date().toISOString().slice(11, 19)} ${kind} ${JSON.stringify(fields)}\n`);};
const inventory = JSON.parse(readFileSync(join(STORE, "fleet/power/inventory.json"), "utf8"));
const devices = [...new Map(inventory.outlets.filter(outlet => !PROTECTED_DEVICES.has(outlet.id)).map(outlet => [outlet.id, outlet.host])).entries()].map(([id, host]) => ({id, host}));
const allDevices = [...new Map(inventory.outlets.map(outlet => [outlet.id, outlet.host])).entries()].map(([id, host]) => ({id, host}));
const machines = readdirSync(join(STORE, "fleet/mesh/roster")).filter(name => /^g1-[a-z0-9-]+\.json$/u.test(name)).map(name => JSON.parse(readFileSync(join(STORE, "fleet/mesh/roster", name), "utf8"))).filter(entry => !PROTECTED.has(entry.originId)).map(entry => ({origin: entry.originId, addresses: entry.addresses ?? [], macs: entry.macs ?? []}));
const rpc = async (host, method, query = "") => (await fetch(`http://${host}/rpc/${method}${query ? `?${query}` : ""}`, {signal: AbortSignal.timeout(3000)})).json();
const ping = address => new Promise(done => {const child = spawn("ping", ["-c1", "-t1", address], {stdio: "ignore"}); child.on("exit", code => done(code === 0)); child.on("error", () => done(false));});
const heartbeat = origin => Math.max(0, ...["ready.json", "memory.json", "attest.json", "metrics/t0.ring"].map(name => {try {return statSync(join(STORE, "origins", origin, name)).mtimeMs;} catch {return 0;}}));
const outlets = new Map(), hosts = new Map(machines.map(machine => [machine.origin, {up: null, misses: 0, downAtMs: null, upAtMs: null}]));
let busy = false;

const describe = async () => {
  const rows = [];
  for (const device of allDevices) {
    try {
      const info = await rpc(device.host, "Shelly.GetDeviceInfo"), config = await rpc(device.host, "Shelly.GetConfig");
      for (const key of Object.keys(config).filter(key => key.startsWith("switch:"))) rows.push({outlet: `${device.id}.${config[key].id}`, device: device.id, deviceName: info.name, ip: device.host, mac: info.mac, model: info.model, channel: config[key].id, outletName: config[key].name});
    } catch (error) {rows.push({device: device.id, ip: device.host, error: String(error?.message ?? error)});}
  }
  log("devices", {rows});
  log("machines", {rows: machines.map(machine => ({...machine, host: (() => {try {return JSON.parse(readFileSync(join(STORE, "origins", machine.origin, "ready.json"), "utf8")).host;} catch {return null;}})(), heartbeatAgeS: Math.round((Date.now() - heartbeat(machine.origin)) / 1000)}))});
};

const pollOutlets = async () => {
  await Promise.all(allDevices.map(async device => {
    let status;
    try {status = await rpc(device.host, "Shelly.GetStatus");} catch {
      for (const [key, state] of outlets) if (key.startsWith(`${device.id}.`)) state.reachable = false;
      if (!outlets.has(`${device.id}.?`)) {outlets.set(`${device.id}.?`, {reachable: false}); log("device-unreachable", {device: device.id, ip: device.host});}
      return;
    }
    if (outlets.get(`${device.id}.?`)?.reachable === false) {outlets.delete(`${device.id}.?`); log("device-back", {device: device.id, ip: device.host});}
    for (const key of Object.keys(status).filter(key => key.startsWith("switch:"))) {
      const id = `${device.id}.${status[key].id}`, watts = status[key].apower ?? 0, state = outlets.get(id) ?? {watts, on: status[key].output, everOn: false, lowSinceMs: null, host: device.host, channel: status[key].id, protected: PROTECTED_DEVICES.has(device.id)};
      state.watts = watts; state.on = status[key].output; state.reachable = true;
      if (watts >= ON_WATTS) {state.everOn = true; state.lowSinceMs = null; state.lastOnMs = Date.now();}
      else if (watts < OFF_WATTS) state.lowSinceMs ??= Date.now();
      outlets.set(id, state);
    }
  }));
};

const pollHosts = async () => {
  await Promise.all(machines.map(async machine => {
    const state = hosts.get(machine.origin), up = (await Promise.all(machine.addresses.map(ping))).some(Boolean);
    if (up) {state.misses = 0; if (state.up === false) {state.upAtMs = Date.now(); log("machine-up", {origin: machine.origin});} state.up = true; return;}
    state.misses++;
    if (state.misses >= DOWN_POLLS && state.up !== false) {if (state.up === true) {state.downAtMs = Date.now(); log("machine-down", {origin: machine.origin});} state.up = false;}
  }));
};

const snapshot = () => ({running: [...outlets].filter(([, state]) => state.reachable && state.watts >= ON_WATTS).map(([id]) => id), up: [...hosts].filter(([, state]) => state.up).map(([origin]) => origin)});

const cycle = async (id, state) => {
  busy = true;
  const now = Date.now(), paired = [...hosts].filter(([, host]) => host.up === false && host.downAtMs !== null && now - host.downAtMs < PAIR_WINDOW_MS && !host.claimed).map(([origin]) => origin);
  log("outlet-dropped", {outlet: id, watts: state.watts, pairedMachines: paired});
  if (state.protected || state.watts >= OFF_WATTS) {log("cut-refused", {outlet: id, reason: state.protected ? "protected" : "draws power"}); busy = false; return;}
  const before = snapshot();
  await rpc(state.host, "Switch.Set", `id=${state.channel}&on=false`);
  log("cut", {outlet: id});
  const until = Date.now() + CUT_MS;
  while (Date.now() < until) {await sleep(2000); await Promise.all([pollOutlets(), pollHosts()]);}
  const after = snapshot(), lostOutlets = before.running.filter(other => !after.running.includes(other)), lostMachines = before.up.filter(other => !after.up.includes(other));
  log("cut-check", {outlet: id, otherOutletsDropped: lostOutlets, otherMachinesDown: lostMachines, ok: lostOutlets.length === 0 && lostMachines.length === 0});
  await rpc(state.host, "Switch.Set", `id=${state.channel}&on=true`);
  log("restored", {outlet: id});
  const started = Date.now(), downNow = [...hosts].filter(([, host]) => host.up === false).map(([origin]) => origin);
  let peak = 0, booted = null;
  while (Date.now() - started < BOOT_MS) {
    await sleep(3000); await Promise.all([pollOutlets(), pollHosts()]);
    peak = Math.max(peak, outlets.get(id)?.watts ?? 0);
    const back = downNow.filter(origin => hosts.get(origin).up && hosts.get(origin).upAtMs >= started);
    if (back.length > 0) {booted = back; break;}
  }
  for (const origin of paired) hosts.get(origin).claimed = true;
  for (const origin of booted ?? []) hosts.get(origin).claimed = false;
  log("result", {outlet: id, pairedOnShutdown: paired, bootedAfterRestore: booted, bootSeconds: booted ? Math.round((Date.now() - started) / 1000) : null, peakWattsAfterRestore: peak, cutCheck: {otherOutletsDropped: lostOutlets, otherMachinesDown: lostMachines}, verdict: paired.length === 1 && booted?.length === 1 && paired[0] === booted[0] && lostOutlets.length === 0 && lostMachines.length === 0 ? "confirmed" : "review"});
  state.everOn = false; state.lowSinceMs = null; state.handled = true;
  busy = false;
};

mkdirSync(join(out, ".."), {recursive: true});
await describe();
await Promise.all([pollOutlets(), pollHosts()]);
log("start", {...snapshot(), outlets: Object.fromEntries([...outlets].map(([id, state]) => [id, state.reachable === false ? null : state.watts]))});
const unmeteredReported = new Set();
for (;;) {
  await sleep(2000);
  if (busy) continue;
  await Promise.all([pollOutlets(), pollHosts()]);
  const drop = [...outlets].find(([, state]) => state.reachable && state.everOn && !state.handled && state.lowSinceMs !== null && Date.now() - state.lowSinceMs >= OFF_HOLD_MS);
  if (drop) {await cycle(...drop); continue;}
  for (const [id, state] of outlets) if (state.handled && state.watts >= ON_WATTS) state.handled = false;
  for (const [origin, host] of hosts) if (host.up === false && host.downAtMs !== null && Date.now() - host.downAtMs > 90000 && !host.claimed && !unmeteredReported.has(`${origin}@${host.downAtMs}`)) {unmeteredReported.add(`${origin}@${host.downAtMs}`); log("machine-down-without-outlet", {origin, downForS: Math.round((Date.now() - host.downAtMs) / 1000), unreachableDevices: [...outlets].filter(([key, state]) => key.endsWith(".?") && state.reachable === false).map(([key]) => key.slice(0, -2))});}
}
