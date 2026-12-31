import { inspectMountedNest } from "./mount-observation.mjs";
import { inspect } from "node:util";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
const root = join(dirname(fileURLToPath(import.meta.url)), "..", "🗑️generated");
try {
  await inspectMountedNest(join(root, "site-r5r4"), join(root, "canvas-2d-live"), { diagnostic: "canvas-2d-live", domEvidence: true });
} catch (error) {
  console.error(inspect(error, { depth: 12 }));
  process.exitCode = 1;
}
