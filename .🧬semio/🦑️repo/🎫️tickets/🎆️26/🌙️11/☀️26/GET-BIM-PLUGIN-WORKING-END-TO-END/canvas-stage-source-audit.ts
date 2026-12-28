import { statSync } from "node:fs";
import { resolve } from "node:path";
import { runtimeAssetStageTrees } from "../../../../../../../🧰️framework/🔨️modules/🖼️canvas/🔌️runtime-assets/🚚️staging/🟦️.ts";
const root = resolve("."), products = resolve(root, ".cache/b/p");
for (const mode of ["prototype", "release"]) for (const tree of runtimeAssetStageTrees(products, mode)) {
  let bytes = 0;
  for (const file of tree.files) { const status = statSync(resolve(root, file.source)); if (!status.isFile()) throw Error(`Not a file: ${file.source}`); bytes += status.size; }
  console.log(JSON.stringify({mode, owner:tree.owner, destination:tree.destination, files:tree.files.length, bytes}));
}
