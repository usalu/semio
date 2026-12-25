/** 💽️ Mounts the products partition of the copy before anything is cloned into it, else the mount would hide the clone: run through `site-launch.ts <copy> <this file> <copy>`. */
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const app = process.argv[2]!;
const load = (path: string) => import(pathToFileURL(join(app, path)).href);
const { receiveScriptProcessInvocation } = await load("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
const { scriptCompilerAdmissionControlV1 } = await load("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts");
const { withRepositoryCacheStoreV1, repositoryCachePartitionRootDataV1 } = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts");
await receiveScriptProcessInvocation(process.env, (invocation: unknown) => withRepositoryCacheStoreV1(app, "products", invocation, scriptCompilerAdmissionControlV1(invocation, "vite:site-mount", 0), async () => console.log(`mounted ${repositoryCachePartitionRootDataV1(app, "products")}`)));
