import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, statSync } from "node:fs";
import { join, resolve } from "node:path";

const workspace = resolve(import.meta.dir, "../../../../../../..");
const managed = await import(join(workspace, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts"));
const ownerRoot = join(import.meta.dir, "🗑️generated", "hub-repaired-trace-dec16-owner");
const cache = join(workspace, ".cache/b/r/m/u");
const lane = managed.lanePathsV1(cache, "q369692");
const proc = (pid: number, field: string) => execFileSync("ps", ["-p", String(pid), "-o", field + "="], { encoding: "utf8" }).trim();
const exact = (pid: number, birth: string, parent: number, group: number) =>
  proc(pid, "lstart") === birth && Number(proc(pid, "ppid")) === parent && Number(proc(pid, "pgid")) === group;
const owner = 97881, cargo = 737, wrapper = 2132;
const ownerBirth = "Wed Dec 16 18:49:19 2026";
const cargoBirth = "Wed Dec 16 18:52:14 2026";
const wrapperBirth = "Wed Dec 16 18:53:11 2026";

const mode = process.argv.at(-1);
if (process.platform !== "darwin" || (mode !== "--verify" && mode !== "--recover-exact-stalled-cargo")) throw Error("Exact macOS recovery mode required");
if (readFileSync(join(ownerRoot, "owner.pid"), "utf8").trim() !== String(owner) || existsSync(join(ownerRoot, "owner.exit"))) throw Error("Owner markers changed");
if (!exact(owner, ownerBirth, 97880, owner) || !exact(cargo, cargoBirth, owner, cargo) || !exact(wrapper, wrapperBirth, cargo, cargo)) throw Error("Owner process identity changed");
if (!proc(wrapper, "state").startsWith("S") || Number(proc(wrapper, "%cpu")) !== 0 || !proc(wrapper, "command").includes("--crate-name semio_ui_contract_identity ")) throw Error("Stalled wrapper state changed");
const all = execFileSync("ps", ["-axo", "pid=,ppid=,pgid="], { encoding: "utf8" }).trim().split("\n").map(line => line.trim().split(/\s+/u).map(Number));
const cargoGroup = all.filter(([, , group]) => group === cargo).map(([pid]) => pid).sort((a, b) => a - b);
if (cargoGroup.join() !== [cargo, wrapper].join() || all.some(([, parent]) => parent === wrapper)) throw Error("Cargo group or compiler children changed");
if (statSync(lane.base).dev !== 16777259 || statSync(join(cache, "l")).dev !== 16777259) throw Error("Product lane filesystem changed");
const sample = join(import.meta.dir, "🗑️generated", "hub-unit-trace-pid2132.sample.txt");
if (!existsSync(sample) || !readFileSync(sample, "utf8").includes("openat$NOCANCEL")) throw Error("Kernel wait sample absent");
const log = readFileSync(join(ownerRoot, "owner.log"), "utf8");
if ((log.match(/"reason":"compiler-artifact"/gu) ?? []).length !== 319) throw Error("Cargo artifact stream has moved");
if (mode === "--verify") { console.log("Exact stalled Cargo ownership and fallback lane verified"); process.exit(0); }
if (!managed.holdLaneV1(cache, "q369692", Date.now())) throw Error("Unable to record exact compiler lane restart hold");
const retained = managed.readLaneV1(cache, "q369692");
if (!retained?.holdUntilMs || retained.holdUntilMs <= Date.now()) throw Error("Exact compiler lane restart hold is absent");
console.log("Recorded exact stable product lane restart hold. Sending SIGINT to the stalled Cargo group only.");
process.kill(-cargo, "SIGINT");
