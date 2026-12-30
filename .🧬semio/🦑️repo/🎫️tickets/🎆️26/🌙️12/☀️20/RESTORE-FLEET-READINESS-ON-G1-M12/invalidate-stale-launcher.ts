import { createHash } from "node:crypto";
import { existsSync, readFileSync, realpathSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import { pathToFileURL } from "node:url";

const root = realpathSync(process.cwd());
const machine = JSON.parse(readFileSync(join(root, ".cache/f/machine.json"), "utf8"));
const sync = JSON.parse(readFileSync(join(root, ".cache/f/sync.json"), "utf8"));
if (process.platform !== "darwin" || machine.originId !== "g1-m12" || machine.groupId !== "g1" ||
    sync.version !== 1 || sync.enabled !== false || sync.intent !== "deliberate") {
  throw Error("Expected g1-m12 with synchronization deliberately paused");
}

const home = homedir();
const host = join(home, "Library/Application Support/semio/fleet/host/SemioFleetHost.app/Contents/MacOS/SemioFleetHost");
const service = spawnSync("/bin/launchctl", ["print", `gui/${process.getuid!()}/tech.semio.fleet.replica`], { encoding: "utf8", timeout: 5000 });
if (service.status !== 0 || !service.stdout.includes(`program = ${host}`)) {
  throw Error("Expected the replica LaunchAgent to use the signed fleet host");
}

const module = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🔐️consent/🟨️.mjs");
const { invalidateLauncherMarkerV1, launcherMarkerPathV1 } = await import(pathToFileURL(module).href);
const receipt = launcherMarkerPathV1(root, { home });
const retained = new URL("./🗑️generated/service-custody-20261227/launcher-receipt.json", import.meta.url);
const bytes = readFileSync(receipt);
if (!bytes.equals(readFileSync(retained))) throw Error("The current receipt differs from the verified retained copy");
const launcher = join(home, ".local/share/semio/launcher/bin/repo");
const digest = createHash("sha256").update(readFileSync(launcher)).digest("hex");
if (JSON.parse(bytes.toString()).sha256 !== digest) throw Error("Receipt does not name the obsolete launcher");

invalidateLauncherMarkerV1(root, { home });
if (existsSync(receipt)) throw Error("The stale launcher receipt is still present");
console.log("Invalidated the obsolete local launcher receipt. The saved receipt and macOS privacy permissions are intact.");
