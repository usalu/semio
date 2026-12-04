/** 🥾 Checks the Process3D React Original against its declared generator fixture. */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { Database } from "bun:sqlite";

const root = process.cwd();
const birth = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth");
const { argv, allowed } = JSON.parse(readFileSync(join(birth, "🧫️fixtures/playground-generated.json"), "utf8"));
const { rootDevPlaygroundFreshCapabilitiesV1 } = await import(pathToFileURL(join(birth, "🟦️.ts")).href);
const { generatedScanPortsV1 } = await import(pathToFileURL(join(birth, "../📡️scan-feed/🟦️.ts")).href);
const { generatedPrerequisiteArgumentsV1 } = await import(pathToFileURL(join(root, "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🏭️generated-owner/🟦️.ts")).href);
const oldRequests = await generatedPrerequisiteArgumentsV1(root, generatedScanPortsV1(root));
const capabilities = await rootDevPlaygroundFreshCapabilitiesV1(root, argv, {});
if (!capabilities) throw new Error("Missing Original capabilities");
const requests: string[][] = capabilities.launches;
if (JSON.stringify(requests[0]) !== JSON.stringify(["repo", ...argv])) throw new Error("Original launch changed");
const db = new Database(":memory:");
try {
  const unexpected = db.query("SELECT value FROM json_each(?1) EXCEPT SELECT value FROM json_each(?2)")
    .all(JSON.stringify(requests.slice(1).map(request => request[2])), JSON.stringify(allowed));
  if (unexpected.length) throw new Error(`Unexpected generator targets: ${JSON.stringify(unexpected)}`);
  console.log(JSON.stringify({ original: requests[0], generated: requests.slice(1), oldRequests }));
} finally { db.close(); }
