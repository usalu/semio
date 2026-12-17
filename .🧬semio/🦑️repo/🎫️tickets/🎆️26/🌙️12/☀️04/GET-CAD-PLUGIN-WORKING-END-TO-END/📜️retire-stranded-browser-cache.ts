import { lstatSync, realpathSync, rmSync, statfsSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const workspace = fileURLToPath(new URL("../../../../../../../", import.meta.url));
const products = realpathSync(join(workspace, ".cache", "b", "p"));
const active = join(products, "m");
const candidate = join(products, "m-stranded-1795994519085", "browser");
const host = lstatSync(products);
const mounted = lstatSync(active);
const stale = lstatSync(candidate);
if (mounted.dev === host.dev || realpathSync(active) !== active || !stale.isDirectory() || stale.dev !== host.dev || realpathSync(candidate) !== candidate) throw Error("Original stranded browser cache outside the active products image required");
if (!lstatSync(join(active, "browser", "prototype", "modules")).isDirectory() || !lstatSync(join(candidate, "prototype", "modules")).isDirectory()) throw Error("Existing replacement and old browser module outputs required");
const before = statfsSync(products, { bigint: true });
rmSync(candidate, { recursive: true });
const after = statfsSync(products, { bigint: true });
console.log(JSON.stringify({ retired: candidate, before: String(before.bavail * before.bsize), after: String(after.bavail * after.bsize) }));
