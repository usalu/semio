/** 🧾️ Reports selected model descriptor presence, identity and channel, without writing outputs. */
import { readFile, stat } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { componentPassPlanV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🟦️.ts";
import { parseComponentSourceOwnerV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🔎️discovery/🟦️.ts";
const root = process.cwd(), pin = JSON.parse(await readFile(resolve(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔖️channel-version/📌️pin/🔣️.json"), "utf8")).channelVersion;
const packages = componentPassPlanV1(root, undefined, "release").passes.flatMap(pass => pass.packages);
const issues: unknown[] = [];
for (const pkg of packages) {
  try {
    const manifest = resolve(root, pkg.manifest), owner = parseComponentSourceOwnerV1(manifest, root);
    const dir = resolve(dirname(manifest), "../..");
    const descriptor = JSON.parse(await readFile(resolve(dir, "🔣️.json"), "utf8"));
    const packed = await stat(resolve(dir, "🛂️.descriptor.semio"));
    const errors = [descriptor.packageId !== owner.packageId && "packageId", descriptor.manifest?.pluginId !== owner.pluginId && "pluginId", descriptor.executionProtocol?.appChannelVersion !== pin && "channel", !packed.isFile() || packed.size === 0 ? "pack" : false].filter(Boolean);
    if (errors.length) issues.push({name: pkg.name, errors});
  } catch (error) { issues.push({name: pkg.name, error: String(error)}); }
}
console.log(JSON.stringify({pin, selected: packages.length, issues}, null, 2));
if (issues.length) process.exitCode = 1;
