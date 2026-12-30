import { createHash } from "node:crypto";
import { accessSync, constants, readFileSync, realpathSync } from "node:fs";
import { homedir, userInfo } from "node:os";
import { dirname, join, resolve } from "node:path";
import { spawnSync } from "node:child_process";
import { fileURLToPath, pathToFileURL } from "node:url";

const root = realpathSync(process.cwd());
const moduleRoot = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗺️topology");
const { readTopologyV1, workerPartsV1 } = await import(pathToFileURL(join(moduleRoot, "🟦️.ts")).href);
const { maintainServiceDefinitionV1, realServiceDefinitionPortsV1 } = await import(pathToFileURL(join(moduleRoot, "🛠️service/🟦️.ts")).href);
const fail = (message: string): never => { throw Error(message); };
const machine = JSON.parse(readFileSync(join(root, ".cache/f/machine.json"), "utf8"));
const sync = JSON.parse(readFileSync(join(root, ".cache/f/sync.json"), "utf8"));
if (process.platform !== "darwin" || machine.originId !== "g1-m12" || machine.groupId !== "g1") fail("This operator is restricted to g1-m12 on macOS");
if (sync.version !== 1 || sync.enabled !== false || sync.intent !== "deliberate") fail("Expected deliberate sync-off state");
const args = process.argv.slice(2);
if (!(args.length === 1 && args[0] === "--dry-run") && !(args.length === 2 && args[0] === "--apply" && /^[a-f0-9]{64}$/.test(args[1]))) fail("Use --dry-run or --apply <preview-digest>");
const home = homedir(), user = userInfo().username, uid = process.getuid!();
const topology = readTopologyV1();
const parts = workerPartsV1(topology, machine.groupId, "macos");
const fill = (s: string) => s.replaceAll("__WORKER_HOME__", home).replaceAll("__WORKER_USER__", user);
const target = fill(parts.target);
const installed = readFileSync(target, "utf8");
const host = join(home, "Library/Application Support/semio/fleet/host/SemioFleetHost.app/Contents/MacOS/SemioFleetHost");
accessSync(host, constants.X_OK);
const run = (command: string, args: string[], input?: string) => spawnSync(command, args, { encoding: "utf8", input, timeout: 30000 });
const gui = run("/bin/launchctl", ["print", `gui/${uid}`]);
if (gui.status !== 0) fail(`The gui/${uid} launchd domain is unavailable`);
const signature = run("/usr/bin/codesign", ["--verify", "--strict", host]);
if (signature.status !== 0) fail("The expected fleet host does not have a valid signature");
const details = run("/usr/bin/codesign", ["-dv", host]);
if (!`${details.stderr}${details.stdout}`.includes("Identifier=tech.semio.fleet.host")) fail("Unexpected fleet host identity");
const marker = "<key>EnvironmentVariables</key><dict>", end = "<key>HOME</key>";
const start = installed.indexOf(marker), stop = installed.indexOf(end, start);
if (start < 0 || stop < 0) fail("The installed replica environment cannot be preserved by the maintainer");
const environment = installed.slice(start + marker.length, stop);
const state = new Map<string, string>();
const entryDirectory = resolve(dirname(fileURLToPath(import.meta.url)), "🗑️generated/operator-preview");
const paths: string[] = [], commands: string[] = [];
let now = Date.now();
const ports = {
  platform: "macos", home, user, uid, entryDirectory, now: () => now, busy: () => false,
  read(path: string) { if (path === target) return installed; if (path.startsWith(`${entryDirectory}/`)) return state.get(path); return undefined; },
  write(path: string, data: string | Uint8Array) { if (path !== target && !path.startsWith(`${entryDirectory}/`)) fail(`Unexpected write ${path}`); paths.push(path); state.set(path, String(data)); },
  remove(path: string) { if (!path.startsWith(`${entryDirectory}/`)) fail(`Unexpected remove ${path}`); state.delete(path); },
  writable: () => true,
  run(command: string, args: string[]) {
    commands.push([command, ...args].join(" "));
    if (command === "plutil" && args[0] === "-lint") {
      const data = state.get(args[1]);
      if (data === undefined) fail("Missing staged plist");
      const result = run("/usr/bin/plutil", ["-lint", "-"], data);
      return { status: result.status, stdout: result.stdout ?? "" };
    }
    if (command === "launchctl" && ["bootout", "bootstrap"].includes(args[0])) return { status: 0, stdout: "" };
    return fail(`Unexpected command ${command}`);
  }
};
const first = maintainServiceDefinitionV1({ topology, groupId: machine.groupId, ports, quietMilliseconds: 0 });
now++;
const result = first.action === "pending" ? maintainServiceDefinitionV1({ topology, groupId: machine.groupId, ports, quietMilliseconds: 0 }) : first;
if (result.action === "current") {
  if (args[0] !== "--dry-run" || !installed.includes(host) || !installed.includes("/bin/sh") || !installed.includes("boot.sh")) fail("No reviewed service change is available");
  console.log(JSON.stringify({ origin: machine.originId, group: machine.groupId, target, host, gui: `gui/${uid}`, sync, result }, null, 2));
  process.exit(0);
}
if (result.action !== "reloading" || result.services?.join() !== "tech.semio.fleet.replica") fail(`Unexpected plan: ${JSON.stringify(result)}`);
const desired = state.get(target) ?? fail("Replica definition was not staged");
const ds = desired.indexOf(marker), de = desired.indexOf(end, ds);
if (ds < 0 || de < 0 || desired.slice(ds + marker.length, de) !== environment) fail("The replica environment changed");
if (!desired.includes(host) || !desired.includes("/bin/sh") || !desired.includes("boot.sh")) fail("The rendered replica does not use the expected signed host and boot wrapper");
const digest = createHash("sha256").update(installed).update("\0").update(desired).digest("hex");
const rollbackState = new Map<string, string>();
const rollbackPorts = {
  ...ports,
  read(path: string) { if (path === target) return rollbackState.get(path) ?? installed; return rollbackState.get(path); },
  write(path: string, data: string | Uint8Array) { if (path !== target && !path.startsWith(`${entryDirectory}/`)) fail(`Unexpected test write ${path}`); rollbackState.set(path, String(data)); },
  remove(path: string) { rollbackState.delete(path); },
  run(command: string, argv: string[]) { return { status: command === "launchctl" && argv[0] === "bootstrap" ? 1 : 0, stdout: "" }; }
};
const rollbackFirst = maintainServiceDefinitionV1({ topology, groupId: machine.groupId, ports: rollbackPorts, quietMilliseconds: 0 });
now++;
const rollbackResult = rollbackFirst.action === "pending" ? maintainServiceDefinitionV1({ topology, groupId: machine.groupId, ports: rollbackPorts, quietMilliseconds: 0 }) : rollbackFirst;
if (rollbackResult.action !== "refused" || rollbackState.get(target)?.trimEnd() !== installed.trimEnd()) fail("Synthetic reload failure did not restore the replica plist");
if (args[0] === "--dry-run") {
  console.log(JSON.stringify({ origin: machine.originId, group: machine.groupId, target, host, gui: `gui/${uid}`, sync, result, rollbackTest: rollbackResult.action, digest, writes: paths, commands, desired }, null, 2));
} else {
  if (args[1] !== digest) fail("The current plan does not match the reviewed preview digest");
  const liveEntry = join(home, "Library/Application Support/semio/fleet/entry");
  const serviceDirectory = join(liveEntry, "service-definition");
  const real = realServiceDefinitionPortsV1(liveEntry, () => false, "macos", home, user, uid);
  const allowed = new Set(["state.json", "tech.semio.fleet.replica.next", "tech.semio.fleet.replica.previous", "reload.sh", "tech.semio.fleet.replica.reload.plist", "result.json"]);
  const local = (path: string) => dirname(path) === serviceDirectory && allowed.has(path.slice(serviceDirectory.length + 1));
  const guard = () => {
    const identity = JSON.parse(readFileSync(join(root, ".cache/f/machine.json"), "utf8"));
    const currentSync = JSON.parse(readFileSync(join(root, ".cache/f/sync.json"), "utf8"));
    if (identity.originId !== "g1-m12" || identity.groupId !== "g1" || currentSync.version !== 1 || currentSync.enabled !== false || currentSync.intent !== "deliberate") fail("Machine identity or sync-off state changed");
    if (readFileSync(target, "utf8") !== installed) fail("The replica definition changed after preview");
    if (run("/usr/bin/codesign", ["--verify", "--strict", host]).status !== 0 || run("/bin/launchctl", ["print", `gui/${uid}`]).status !== 0) fail("Signed host or graphical domain is no longer available");
  };
  const live = {
    ...real,
    read(path: string) { if (path === target || local(path)) return real.read(path); return undefined; },
    write(path: string, data: string | Uint8Array, mode?: number) {
      if (path === target) {
        const text = String(data).trimEnd(), current = readFileSync(target, "utf8").trimEnd();
        if (text === desired.trimEnd()) { guard(); }
        else if (text !== installed.trimEnd() || current !== desired.trimEnd()) fail("Maintainer produced an unreviewed definition or rollback");
      }
      else if (!local(path)) fail(`Unexpected write ${path}`);
      real.write(path, data, mode);
    },
    remove(path: string) { if (!local(path)) fail(`Unexpected remove ${path}`); real.remove(path); },
    run(command: string, argv: string[]) {
      if (command === "plutil" && argv[0] === "-lint" && local(argv[1])) return real.run(command, argv);
      if (command === "launchctl" && argv[0] === "bootout" && argv[1] === `gui/${uid}/tech.semio.fleet.replica.reload`) return real.run(command, argv);
      if (command === "launchctl" && argv[0] === "bootstrap" && argv[1] === `gui/${uid}` && argv[2] === join(serviceDirectory, "tech.semio.fleet.replica.reload.plist")) {
        const currentSync = JSON.parse(readFileSync(join(root, ".cache/f/sync.json"), "utf8"));
        if (currentSync.enabled !== false || currentSync.intent !== "deliberate" || readFileSync(target, "utf8").trimEnd() !== desired.trimEnd()) return { status: 1, stdout: "State changed before reload" };
        return real.run(command, argv);
      }
      return fail(`Unexpected command ${command}`);
    }
  };
  guard();
  let applied = maintainServiceDefinitionV1({ topology, groupId: machine.groupId, ports: live, quietMilliseconds: 0 });
  if (applied.action === "pending") { guard(); applied = maintainServiceDefinitionV1({ topology, groupId: machine.groupId, ports: live, quietMilliseconds: 0 }); }
  console.log(JSON.stringify({ digest, result: applied, serviceDirectory }, null, 2));
  if (applied.action !== "reloading" || applied.services?.join() !== "tech.semio.fleet.replica") fail("The replica reload did not start; inspect its service-definition state and previous plist");
}
