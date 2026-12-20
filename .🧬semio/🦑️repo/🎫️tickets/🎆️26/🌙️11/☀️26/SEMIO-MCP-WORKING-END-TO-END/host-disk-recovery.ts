import { statfsSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const workspace = process.cwd();
const modulePath = resolve(workspace, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts");
const { collectMachineBoundsV1, relieveMachineVolumeV1 } = await import(pathToFileURL(modulePath).href);
const uid = process.getuid?.();
if (uid === undefined) throw Error("Current account required for this host operation");
const signal = AbortSignal.timeout(210_000);
const free = () => { const sample = statfsSync(workspace); return sample.bavail * sample.bsize; };
const dryRun = !process.argv.includes("--apply");
const context = { workspace, home: homedir(), tmp: tmpdir(), uid, environment: process.env, dryRun, language: "en", report: console.log };
const freeBefore = free();
if (dryRun) console.log(JSON.stringify(await collectMachineBoundsV1(context, "en", signal)));
else await relieveMachineVolumeV1(context, { root: workspace, targetFreeBytes: 30 * 1024 ** 3, signal });
console.log(JSON.stringify({ freeBefore, freeAfter: free() }));
