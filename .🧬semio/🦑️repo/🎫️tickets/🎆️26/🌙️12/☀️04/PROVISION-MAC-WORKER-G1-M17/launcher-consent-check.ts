import {spawnSync} from "node:child_process";
import {join} from "node:path";

const root = process.cwd();
const resident = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident");
const {ensureLauncherConsentV1} = await import(join(resident, "🏗️composition/🌐️host/🍎️launchd/🟨️.mjs"));
const {launcherStateV1} = await import(join(resident, "🔐️consent/🟨️.mjs"));
const result = ensureLauncherConsentV1({
  root,
  probeScript: join(resident, "🔐️consent/🔎️probe/🟨️.mjs"),
  run(program: string, args: readonly string[]) {
    const child = spawnSync(program, [...args], {encoding: "utf8", timeout: 10000});
    return {status: child.status ?? 1, stdout: child.stdout ?? ""};
  },
});
console.log(JSON.stringify({result, proof: launcherStateV1(root)}));
if (result.state !== "ready") process.exitCode = 4;
