import { performance } from "node:perf_hooks";
import { captureRelease } from "./stage-pages.mjs";
const started = performance.now();
const result = await captureRelease(process.argv[2]);
console.log(JSON.stringify({ files: result.files.length, milliseconds: Math.round(performance.now()-started), maximumResidentKiB: process.resourceUsage().maxRSS }));
