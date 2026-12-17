import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, statSync } from "node:fs";
import { join, resolve } from "node:path";

const workspace = resolve(import.meta.dir, "../../../../../../..");
const managed = await import(join(workspace, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts"));
const ownerRoot = join(import.meta.dir, "🗑️generated", "hub-repaired-serial-dec16-owner");
const cache = join(workspace, ".cache/b/r/m/u");
const lane = managed.lanePathsV1(cache, "q369692");
const proc = (pid: number, field: string) => execFileSync("ps", ["-p", String(pid), "-o", field + "="], { encoding: "utf8" }).trim();
const exact = (pid: number, birth: string, parent: number, group: number) =>
  proc(pid, "lstart") === birth && Number(proc(pid, "ppid")) === parent && Number(proc(pid, "pgid")) === group;
const owner = 26568, cargo = 29123, wrapper = 70947;
const ownerBirth = "Wed Dec 16 10:51:20 2026";
const cargoBirth = "Wed Dec 16 10:55:00 2026";
const wrapperBirth = "Wed Dec 16 18:13:44 2026";

if (process.platform !== "darwin" || process.argv.at(-1) !== "--recover-exact-stalled-cargo") throw Error("Exact macOS recovery mode required");
if (readFileSync(join(ownerRoot, "owner.pid"), "utf8").trim() !== String(owner) || existsSync(join(ownerRoot, "owner.exit"))) throw Error("Owner markers changed");
if (!exact(owner, ownerBirth, 26558, owner) || !exact(cargo, cargoBirth, owner, cargo) || !exact(wrapper, wrapperBirth, cargo, cargo)) throw Error("Owner process identity changed");
if (!proc(wrapper, "state").startsWith("S") || Number(proc(wrapper, "%cpu")) !== 0 || !proc(wrapper, "command").includes("--crate-name semio_s_artifact_stdio_semio_flow_io ")) throw Error("Stalled wrapper state changed");
const all = execFileSync("ps", ["-axo", "pid=,ppid=,pgid="], { encoding: "utf8" }).trim().split("\n").map(line => line.trim().split(/\s+/u).map(Number));
const cargoGroup = all.filter(([, , group]) => group === cargo).map(([pid]) => pid).sort((a, b) => a - b);
if (cargoGroup.join() !== [cargo, wrapper].join() || all.some(([, parent]) => parent === wrapper)) throw Error("Cargo group or compiler children changed");
if (statSync(lane.base).dev !== 16777303 || statSync(join(cache, "l")).dev !== 16777259) throw Error("Product lane filesystem changed");
if (!managed.holdLaneV1(cache, "q369692", Date.now())) throw Error("Unable to record exact compiler lane restart hold");
const retained = managed.readLaneV1(cache, "q369692");
if (!retained?.holdUntilMs || retained.holdUntilMs <= Date.now()) throw Error("Exact compiler lane restart hold is absent");
console.log("Recorded exact stable product lane restart hold. Sending SIGINT to the stalled Cargo group only.");
process.kill(-cargo, "SIGINT");
