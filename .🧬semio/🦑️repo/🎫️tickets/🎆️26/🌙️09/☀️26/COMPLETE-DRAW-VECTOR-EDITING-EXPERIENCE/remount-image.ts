import { join, resolve } from "node:path";
import { existsSync } from "node:fs";
import { attachNativeImageV1, detachStrandedNativeImageV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔗️attach/🟦️.ts";
import { createNativeImageExecRunnerV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔁️detach/🟦️.ts";

const directory = resolve(process.argv[2]!), root = join(directory, "m"), image = join(directory, "fixed.dmg");
if (!existsSync(image)) throw new Error("No image at " + image);
const run = createNativeImageExecRunnerV1({ timeout: 120_000, maxBuffer: 16 * 1024 * 1024 });
const listed = await run("/sbin/mount", []);
if (listed.includes(" on " + root + " ")) console.log("already mounted", root);
else {
  console.log("released the unmounted attachment:", await detachStrandedNativeImageV1(run, image));
  await attachNativeImageV1(run, root, image);
  console.log("mounted", root);
}
