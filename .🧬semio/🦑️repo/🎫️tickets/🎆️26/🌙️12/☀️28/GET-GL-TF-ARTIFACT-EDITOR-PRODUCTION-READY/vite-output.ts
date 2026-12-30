import { resolve } from "node:path";
import { repositoryCachePartitionRootDataV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts";
import { viteStorageLayoutV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🌐️vite/💾️storage/🟦️.ts";

const destination = process.argv[2];
if (!destination) throw new Error("Missing Vite product path output");
const workspace = resolve(".");
const products = repositoryCachePartitionRootDataV1(workspace, "products");
const { output } = viteStorageLayoutV1(products, "release", "os-dev:stdio-gltf:react");
await Bun.write(destination, `${output}\n`);
