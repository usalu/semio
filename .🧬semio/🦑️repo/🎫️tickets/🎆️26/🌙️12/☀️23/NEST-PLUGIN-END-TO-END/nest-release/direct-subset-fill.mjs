import { inspectMountedNest } from "./mount-observation.mjs";
import { inspect } from "node:util";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
const root = join(dirname(fileURLToPath(import.meta.url)), "..", "🗑️generated");
const mode = process.argv[2];
if (!["subset-sum", "fill-tool", "fill-tool-run"].includes(mode)) throw new Error("Unknown diagnostic");
try { await inspectMountedNest(join(root, "site-r5r4"), join(root, mode + "-retry"), { diagnostic: mode, domEvidence: true }); }
catch (error) { console.error(inspect(error, { depth: 12 })); process.exitCode = 1; }
