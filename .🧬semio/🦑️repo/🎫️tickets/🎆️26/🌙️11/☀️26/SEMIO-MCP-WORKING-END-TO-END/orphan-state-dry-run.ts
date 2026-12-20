import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const workspace = process.cwd();
const modulePath = resolve(workspace, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🧟️orphan-state-roots/🟦️.ts");
const { realOrphanStateRootPortsV1, sweepOrphanStateRootsV1 } = await import(pathToFileURL(modulePath).href);
const signal = AbortSignal.timeout(45_000);
const own = process.env.SEMIO_MACHINE_STATE_DIRECTORY ?? resolve(workspace, ".cache");
const ports = realOrphanStateRootPortsV1({ checkout: workspace, own, signal });
console.log(JSON.stringify(await sweepOrphanStateRootsV1(ports, { dryRun: true, signal }), null, 2));
