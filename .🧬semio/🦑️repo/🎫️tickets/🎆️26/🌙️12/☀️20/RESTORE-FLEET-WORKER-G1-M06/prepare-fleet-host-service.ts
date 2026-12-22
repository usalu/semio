import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { homedir, userInfo } from "node:os";
import { join } from "node:path";
import { readTopologyV1, workerPartsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗺️topology/🟦️.ts";
import { maintainServiceDefinitionV1, realServiceDefinitionPortsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗺️topology/🛠️service/🟦️.ts";
import { hostPathsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/../🏠️host/🟨️.mjs";
import { signatureClassV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🟨️.mjs";

const home = homedir();
const entry = join(home, "Library", "Application Support", "semio", "fleet", "entry");
const worktree = process.cwd();
const machine = JSON.parse(readFileSync(join(worktree, ".cache", "f", "machine.json"), "utf8"));
const installed = JSON.parse(readFileSync(join(entry, "entry.json"), "utf8"));
const apply = process.argv[2] === "apply-after-consent";
const uid = process.getuid?.();
if (process.platform !== "darwin" || !uid || machine.originId !== "g1-m06" || installed.worktree !== worktree || installed.store !== "/Volumes/semio-store") throw new Error("Exact existing g1-m06 worker service required");
if (signatureClassV1(hostPathsV1(home).app) !== "stable") throw new Error("Verified stable fleet host signature required");
const topology = readTopologyV1();
const expectedTemplate = "__WORKER_HOME__/Library/Application Support/semio/fleet/host/SemioFleetHost.app/Contents/MacOS/SemioFleetHost";
const definition = workerPartsV1(topology, "g1", "macos").definition;
if (!definition?.includes("<key>ProgramArguments</key><array><string>" + expectedTemplate + "</string><string>/bin/sh</string>")) throw new Error("The current renderer must place the signed host before the existing replica command");
if (apply) {
 const result = spawnSync("/bin/launchctl", ["print", "gui/" + uid + "/tech.semio.fleet.host-access-probe.g1-m06"], { encoding: "utf8", timeout: 5000 });
 const output = result.stdout ?? "";
 if (result.status !== 0 || !output.includes(expectedTemplate.replace("__WORKER_HOME__", home)) || !output.includes(join(worktree, ".cache", "f", "machine.json")) || !/^\s*state = not running\s*$/mu.test(output) || !/last exit code = 0(?:\s|$)/u.test(output)) {
  throw new Error("A successful LaunchAgent access probe is required before reloading the fleet service");
 }
}
const ports = realServiceDefinitionPortsV1(entry, () => !apply, "macos", home, userInfo().username, uid);
console.log(JSON.stringify(maintainServiceDefinitionV1({ topology, groupId: "g1", ports })));
