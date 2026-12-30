/** 🧰 Verify the committed Process model descriptors before starting the browser Release. */
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { Database } from "bun:sqlite";

const root = resolve(process.argv[2] ?? process.cwd());
const osModules = "🧰️framework/🛍️products/💻️os/🔨️modules";
const extensionRoot = "✏️s/🔌️plugins/🏭️process/🧩️extensions";
const owners = [
  ["process", "🔌️plugin-modules/🏭️process", "🌎️hub/🧩️compositions/🏭️process/🧩️component"],
  ["process-extension-concrete", "🧩️extension-modules/🏙️process-extension-concrete", extensionRoot + "/🧱️concrete/🧩️component"],
  ["process-extension-metal", "🧩️extension-modules/🔩️process-extension-metal", extensionRoot + "/🔩️metal/🧩️component"],
  ["process-extension-robotic", "🧩️extension-modules/🤖️process-extension-robotic", extensionRoot + "/🤖️robotic/🧩️component"],
  ["process-extension-wood", "🧩️extension-modules/🪓️process-extension-wood", extensionRoot + "/🪵️wood/🧩️component"],
] as const;

const site = JSON.parse(await readFile(join(root, osModules, "🧑‍💻dev/🚚️distribution/🌐️static-site/🎛️sites/🔣️.json"), "utf8")).process;
const configured = [...site.startupRoots, ...site.onDemandRoots].sort();
const expected = owners.map(([, deployment]) => deployment).sort();
if (JSON.stringify(configured) !== JSON.stringify(expected) || expected.some((deployment) => !site.requiredFiles.includes(deployment + "/🔣️.json"))) {
  throw Error("Process source descriptor owners do not cover the configured site roster");
}

const { channelVersion } = JSON.parse(await readFile(join(root, osModules, "🧑‍💻dev/🔖️channel-version/📌️pin/🔣️.json"), "utf8"));
const { verifySemanticDescriptorPairBytesV1 } = await import(pathToFileURL(join(root, osModules, "🔌️plugin/📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts")).href);
const db = new Database(":memory:");
const identity = db.query<{ pluginId: string; channel: number }, [string]>(
  "select json_extract(value, '$.manifest.pluginId') as pluginId, json_extract(value, '$.executionProtocol.appChannelVersion') as channel from (select json(?1) as value)",
);

let failures = 0;
try {
  for (const [pluginId, , directory] of owners) {
    try {
      const [json, pack] = await Promise.all([
        readFile(join(root, directory, "🔣️.json")),
        readFile(join(root, directory, "🛂️.descriptor.semio")),
      ]);
      const row = identity.get(json.toString("utf8"));
      const problems = [];
      if (row?.pluginId !== pluginId || row.channel !== channelVersion) {
        problems.push("SQLite descriptor identity or channel refused (expected " + pluginId + " at " + channelVersion + ", read " + JSON.stringify(row) + ")");
      }
      try {
        const descriptor = verifySemanticDescriptorPairBytesV1(json, pack);
        if (descriptor.pluginId !== pluginId) problems.push("Descriptor pair resolved to " + descriptor.pluginId);
      } catch (error) {
        problems.push(String(error));
      }
      if (problems.length) throw Error(problems.join(" | "));
      console.log(pluginId + " verified at channel " + channelVersion);
    } catch (error) {
      failures++;
      console.error(pluginId + " | " + String(error));
    }
  }
} finally {
  db.close();
}
process.exitCode = failures ? 1 : 0;
