import assert from "node:assert/strict";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { inspectMountedNest } from "./mount-observation.mjs";

const [site, probe] = process.argv.slice(2);
assert.ok(site, "Provide the existing site to diagnose.");
assert.ok(probe === undefined || ["--tools", "--solver", "--artifact", "--resident"].includes(probe), "Unknown browser observation.");
const output = join(fileURLToPath(new URL("../", import.meta.url)), "🗑️generated", "installed-browser");
await inspectMountedNest(site, output, { domEvidence: true, startupTimeout: 25000, actionTimeout: 7000, diagnostic: probe?.slice(2) });
