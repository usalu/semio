import { inspectMountedNest } from "./mount-observation.mjs";
import { fileURLToPath } from "node:url";
const output = fileURLToPath(new URL("../🗑️generated/prior-stock-baseline/" + process.argv[2], import.meta.url));
await inspectMountedNest("/Users/ueli/Documents/nest.semio-tech.com", output, { domEvidence: true, startupTimeout: 25000, actionTimeout: 5000, diagnostic: process.argv[2] });
